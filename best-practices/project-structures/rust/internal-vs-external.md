# Internal vs External Module Organization

## Overview

Rust's module system allows you to control what is public and what is private. Proper organization of internal and external modules creates a clear API surface, prevents implementation details from leaking, and makes code easier to maintain and refactor.

## Key Concepts

### Public vs Private

```rust
// Public: Accessible from outside the crate
pub struct PublicType;
pub fn public_function() {}

// Private: Only accessible within the module
struct PrivateType;
fn private_function() {}

// Pub(crate): Accessible anywhere in the crate
pub(crate) struct CrateVisibleType;

// Pub(super): Accessible in parent module
pub(super) struct ParentVisibleType;

// Pub(in path): Accessible in specific path
pub(in crate::domain) struct DomainVisibleType;
```

## Module Visibility Levels

### Private (Default)

```rust
// src/lib.rs
mod internal {
    pub struct InternalType;
    
    fn private_helper() {}
}

// Only accessible within this module
// internal::InternalType is not accessible from outside
```

### Pub(crate)

```rust
// src/lib.rs
pub(crate) mod shared {
    pub struct SharedType;
}

// Accessible anywhere in the crate
// Not accessible from outside the crate
```

### Pub(super)

```rust
// src/domain/mod.rs
pub mod models {
    pub struct Model;
    
    pub(super) fn helper() {}
}

// helper() is accessible in domain module
// but not in domain::models or outside domain
```

### Pub (Public)

```rust
// src/lib.rs
pub mod api {
    pub struct PublicType;
}

// Accessible from anywhere
// Part of the public API
```

## Organizing Public API

### Clear API Surface

```rust
// src/lib.rs
// Public API - what users of the crate see
pub mod models;
pub mod services;
pub mod errors;

// Re-export commonly used types
pub use models::{Item, ItemId};
pub use services::ItemService;
pub use errors::{Error, Result};

// Private implementation details
mod repository;
mod config;
```

### Re-exports for Convenience

```rust
// src/lib.rs
pub mod prelude {
    pub use crate::models::{Item, ItemId};
    pub use crate::services::ItemService;
    pub use crate::errors::Result;
}

// Users can do: use my_crate::prelude::*;
```

### Sealed Traits

```rust
// src/lib.rs
pub trait PublicTrait: sealed::Sealed {
    fn public_method(&self);
}

mod sealed {
    pub trait Sealed {}
}

// Only types in this crate can implement PublicTrait
```

## Directory Structure with Visibility

```
my-project/
├── src/
│   ├── lib.rs                    # Public API definition
│   ├── prelude.rs                # Convenience re-exports
│   │
│   ├── domain/                   # Public domain module
│   │   ├── mod.rs
│   │   ├── models.rs             # Public models
│   │   └── services.rs           # Public services
│   │
│   ├── repository/               # Public repository trait
│   │   ├── mod.rs
│   │   ├── memory.rs             # Private implementation
│   │   └── database.rs           # Private implementation
│   │
│   ├── errors.rs                 # Public error types
│   │
│   └── internal/                 # Private internal module
│       ├── mod.rs
│       ├── helpers.rs
│       └── utils.rs
```

## Public API Design

### Example: Well-Designed Public API

```rust
// src/lib.rs
pub mod models;
pub mod services;
pub mod errors;

pub use models::{Item, ItemId};
pub use services::ItemService;
pub use errors::{Error, Result};

// src/models.rs
pub struct Item {
    pub id: ItemId,
    pub name: String,
}

pub struct ItemId(String);

impl ItemId {
    pub fn new(id: String) -> Result<Self> {
        if id.is_empty() {
            return Err(Error::InvalidId);
        }
        Ok(ItemId(id))
    }
}

// src/services.rs
pub struct ItemService {
    repository: Box<dyn ItemRepository>,
}

impl ItemService {
    pub fn new(repository: Box<dyn ItemRepository>) -> Self {
        ItemService { repository }
    }

    pub async fn create(&self, name: String) -> Result<Item> {
        let item = Item::new(name)?;
        self.repository.create(item.clone()).await?;
        Ok(item)
    }
}

// Private trait - not part of public API
trait ItemRepository: Send + Sync {
    async fn create(&self, item: Item) -> Result<()>;
    async fn find(&self, id: &ItemId) -> Result<Option<Item>>;
}

// src/errors.rs
pub enum Error {
    InvalidId,
    InvalidName,
    NotFound,
}

pub type Result<T> = std::result::Result<T, Error>;
```

## Internal Module Organization

### Private Implementation Details

```rust
// src/lib.rs
pub mod api;

// Private modules - implementation details
mod repository;
mod config;
mod utils;

// src/repository/mod.rs
use crate::config::Config;
use crate::utils::logging;

pub(crate) struct Repository {
    config: Config,
}

impl Repository {
    pub(crate) fn new(config: Config) -> Self {
        logging::debug("Creating repository");
        Repository { config }
    }
}

// src/config/mod.rs
pub(crate) struct Config {
    database_url: String,
}

// src/utils/mod.rs
pub(crate) mod logging {
    pub(crate) fn debug(msg: &str) {
        eprintln!("[DEBUG] {}", msg);
    }
}
```

## Visibility Patterns

### Pattern 1: Facade Pattern

```rust
// src/lib.rs
pub mod facade {
    use crate::internal::{ComponentA, ComponentB};

    pub struct Facade {
        a: ComponentA,
        b: ComponentB,
    }

    impl Facade {
        pub fn new() -> Self {
            Facade {
                a: ComponentA::new(),
                b: ComponentB::new(),
            }
        }

        pub fn do_something(&self) {
            self.a.step1();
            self.b.step2();
        }
    }
}

mod internal {
    pub(crate) struct ComponentA;
    pub(crate) struct ComponentB;

    impl ComponentA {
        pub(crate) fn new() -> Self { ComponentA }
        pub(crate) fn step1(&self) {}
    }

    impl ComponentB {
        pub(crate) fn new() -> Self { ComponentB }
        pub(crate) fn step2(&self) {}
    }
}
```

### Pattern 2: Builder Pattern

```rust
// src/lib.rs
pub struct ServiceBuilder {
    config: Option<Config>,
}

impl ServiceBuilder {
    pub fn new() -> Self {
        ServiceBuilder { config: None }
    }

    pub fn with_config(mut self, config: Config) -> Self {
        self.config = Some(config);
        self
    }

    pub fn build(self) -> Result<Service> {
        let config = self.config.ok_or(Error::MissingConfig)?;
        Ok(Service::new(config))
    }
}

pub struct Service {
    config: Config,
}

impl Service {
    fn new(config: Config) -> Self {
        Service { config }
    }
}

// Private config module
mod config {
    pub(crate) struct Config;
}
```

### Pattern 3: Trait-Based Abstraction

```rust
// src/lib.rs
pub trait DataStore: Send + Sync {
    fn get(&self, key: &str) -> Result<String>;
    fn set(&self, key: String, value: String) -> Result<()>;
}

pub fn create_memory_store() -> Box<dyn DataStore> {
    Box::new(memory::MemoryStore::new())
}

pub fn create_file_store(path: &str) -> Result<Box<dyn DataStore>> {
    Ok(Box::new(file::FileStore::new(path)?))
}

// Private implementations
mod memory {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    pub(crate) struct MemoryStore {
        data: Mutex<HashMap<String, String>>,
    }

    impl MemoryStore {
        pub(crate) fn new() -> Self {
            MemoryStore {
                data: Mutex::new(HashMap::new()),
            }
        }
    }

    impl DataStore for MemoryStore {
        fn get(&self, key: &str) -> Result<String> {
            self.data
                .lock()
                .unwrap()
                .get(key)
                .cloned()
                .ok_or(Error::NotFound)
        }

        fn set(&self, key: String, value: String) -> Result<()> {
            self.data.lock().unwrap().insert(key, value);
            Ok(())
        }
    }
}

mod file {
    use super::*;

    pub(crate) struct FileStore {
        path: String,
    }

    impl FileStore {
        pub(crate) fn new(path: &str) -> Result<Self> {
            Ok(FileStore {
                path: path.to_string(),
            })
        }
    }

    impl DataStore for FileStore {
        fn get(&self, key: &str) -> Result<String> {
            // Implementation
            todo!()
        }

        fn set(&self, key: String, value: String) -> Result<()> {
            // Implementation
            todo!()
        }
    }
}
```

## Stability and Versioning

### Semantic Versioning with Public API

```rust
// Version 1.0.0
pub struct Item {
    pub id: String,
    pub name: String,
}

// Version 1.1.0 - Adding new public field (breaking in strict semver)
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,  // New field
}

// Better approach: Use builder or constructor
pub struct Item {
    pub id: String,
    pub name: String,
    description: String,  // Private
}

impl Item {
    pub fn new(id: String, name: String) -> Self {
        Item {
            id,
            name,
            description: String::new(),
        }
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn set_description(&mut self, desc: String) {
        self.description = desc;
    }
}
```

## Documentation

### Public API Documentation

```rust
/// Creates a new item with the given name.
///
/// # Arguments
///
/// * `name` - The name of the item
///
/// # Returns
///
/// Returns a new `Item` or an error if the name is invalid.
///
/// # Examples
///
/// ```
/// use my_crate::Item;
///
/// let item = Item::new("My Item".to_string())?;
/// assert_eq!(item.name, "My Item");
/// # Ok::<(), my_crate::Error>(())
/// ```
pub fn new(name: String) -> Result<Item> {
    if name.is_empty() {
        return Err(Error::InvalidName);
    }
    Ok(Item {
        id: ItemId::new(),
        name,
    })
}
```

## Best Practices

### 1. Minimize Public Surface
- Only expose what users need
- Keep implementation details private
- Use pub(crate) for internal APIs
- Provide stable public API

### 2. Clear Boundaries
- Separate public from private
- Use modules to organize
- Document public API
- Maintain backward compatibility

### 3. Encapsulation
- Hide implementation details
- Provide accessor methods
- Use builder patterns for complex types
- Validate at boundaries

### 4. Stability
- Version public API carefully
- Document breaking changes
- Provide deprecation warnings
- Plan for evolution

## Common Pitfalls

### ❌ Leaking Implementation Details
```rust
// Bad: Exposing internal types
pub struct Service {
    pub internal_cache: HashMap<String, String>,
}
```

**Solution**: Make internal fields private

### ❌ Unstable Public API
```rust
// Bad: Changing public API frequently
pub struct Config {
    pub setting1: String,
    pub setting2: String,
    pub setting3: String,  // Added in v0.2
    pub setting4: String,  // Added in v0.3
}
```

**Solution**: Use builder pattern or configuration file

### ❌ Over-Exposing
```rust
// Bad: Exposing too much
pub mod internal {
    pub mod helpers {
        pub mod utils {
            pub fn helper() {}
        }
    }
}
```

**Solution**: Only expose what's needed

## Related Documentation

- **Best Practices**: [best-practices/rust/modular-design.md](../../best-practices/rust/modular-design.md)
- **API Design**: [style-guides/rust.md](../../style-guides/rust.md)
- **Architecture**: [architecture-patterns/rust/modular-composition.md](../../architecture-patterns/rust/modular-composition.md)

