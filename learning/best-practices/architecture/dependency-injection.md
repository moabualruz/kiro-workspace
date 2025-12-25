# Standard: Dependency Injection

## Description

Dependency Injection (DI) is a design pattern that deals with how components get hold of their dependencies. The pattern advocates that a component should not acquire its dependencies by itself; rather, the dependencies should be provided to it.

## Applicability

This standard applies to:

- All projects with complex dependencies
- Applications requiring loose coupling between components
- Systems where testing with mocks is important
- Projects using frameworks with built-in DI support
- Large codebases with many interdependent services

## Requirements

1. **Invert Control of Dependency Creation**
   - Components should not create their own dependencies
   - Dependencies should be provided externally
   - Use constructor injection as primary method
   - Support property injection where appropriate

2. **Use DI Containers Where Appropriate**
   - Leverage framework DI containers (Spring, NestJS, etc.)
   - Configure dependencies declaratively
   - Support automatic wiring
   - Handle dependency resolution

3. **Avoid Service Locator Pattern**
   - Don't use global service locators
   - Prefer explicit dependency declaration
   - Make dependencies visible in constructors
   - Support static analysis of dependencies

4. **Support Constructor Injection**
   - Inject dependencies through constructors
   - Make dependencies immutable
   - Enable easy testing with different implementations
   - Support required vs optional dependencies

## Implementation

### Step 1: Configure DI Container

Set up your framework's DI container with all services and their dependencies.

### Step 2: Define Dependency Scopes

- **Singleton**: Single instance for entire application
- **Transient**: New instance for each request
- **Scoped**: Single instance per request/scope

### Step 3: Handle Circular Dependencies

- Identify circular dependencies early
- Refactor to break cycles
- Use lazy initialization if necessary
- Document why cycles exist

### Step 4: Provide Factory Patterns

For complex object creation, use factory patterns:
- Factory methods
- Builder patterns
- Abstract factories

## Examples

### TypeScript/NestJS DI

```typescript
// Define services
@Injectable()
export class UserRepository {
  // Implementation
}

@Injectable()
export class UserService {
  constructor(private userRepository: UserRepository) {}
}

@Controller('users')
export class UserController {
  constructor(private userService: UserService) {}
}

// Configure module
@Module({
  providers: [UserRepository, UserService, UserController],
})
export class UserModule {}
```

### Kotlin/Spring Boot DI

```kotlin
@Repository
class UserRepository {
    // Implementation
}

@Service
class UserService(private val userRepository: UserRepository) {
    // Implementation
}

@RestController
@RequestMapping("/users")
class UserController(private val userService: UserService) {
    // Implementation
}
```

### Rust Manual DI

```rust
pub struct UserRepository {
    db: Arc<Database>,
}

pub struct UserService {
    repository: Arc<UserRepository>,
}

pub struct UserController {
    service: Arc<UserService>,
}

// In main
let db = Arc::new(Database::new());
let repository = Arc::new(UserRepository::new(db));
let service = Arc::new(UserService::new(repository));
let controller = UserController::new(service);
```

### Rust Factory-Return DI Pattern (Recommended for Multi-Crate Projects)

For Rust projects with many crates, use the **factory-return pattern** to avoid circular dependencies:

```rust
// In common crate (shared infrastructure)
pub struct ServiceEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub instance: Arc<dyn Any + Send + Sync>,
}

pub struct ServiceFactory {
    pub name: &'static str,
    pub create: fn() -> Vec<ServiceEntry>,
}

inventory::collect!(ServiceFactory);

// In each feature crate's di.rs
use common::di::{ServiceEntry, ServiceFactory};

inventory::submit! {
    ServiceFactory::new("my-crate", create_my_crate_services)
}

fn create_my_crate_services() -> Vec<ServiceEntry> {
    vec![
        ServiceEntry::new::<MyService>(Arc::new(MyService::new())),
    ]
}

// In DI crate - collect all services at startup
pub fn build_container() -> Container {
    let services = common::di::collect_all_services();
    // Register all collected services...
}
```

**Key Benefits:**
- **No circular dependencies**: Feature crates only depend on common crate
- **Link-time discovery**: Only linked crates contribute services
- **Feature flag compatible**: Feature gates control which services are registered
- **Decentralized ownership**: Each crate defines its own services

**When to Use:**
- Multi-crate Rust workspaces with DI needs
- Projects where feature crates shouldn't depend on DI infrastructure
- Systems requiring runtime-configurable service sets

## Related Standards

- [Layered Architecture](./layered-architecture.md)
- [Service Layer](./service-layer.md)
- [Repository Pattern](./repository-pattern.md)

## Sources

- **Pattern**: Dependency Injection (Gang of Four Patterns)
- **Extracted from**: 6 workspace documents
- **Industry Standard**: Fundamental pattern in modern frameworks
- **References**:
  - Dependency Injection Principles, Practices, and Patterns by Steven van Deursen
  - Spring Framework Documentation
  - NestJS Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
