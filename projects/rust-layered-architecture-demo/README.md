# Rust Layered Architecture Demo

A comprehensive demonstration of layered (hexagonal) architecture in Rust.

## Architecture Layers

### 1. Domain Layer

Business logic and entities with validation:

```rust
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}

impl User {
    pub fn new(id: u64, name: String, email: String) -> Result<Self, DomainError> {
        // Validation logic
    }
}
```

### 2. Infrastructure Layer

Data access abstraction through repositories:

```rust
pub trait UserRepository: Send + Sync {
    fn save(&self, user: &User) -> Result<(), DomainError>;
    fn find_by_id(&self, id: u64) -> Result<User, DomainError>;
}
```

### 3. Application Layer

Use cases and orchestration:

```rust
pub struct UserService {
    repository: Arc<dyn UserRepository>,
}

impl UserService {
    pub fn create_user(&self, ...) -> Result<User, DomainError> {
        // Orchestration logic
    }
}
```

### 4. Interface Layer

API and user interaction:

```rust
pub struct UserApi {
    service: UserService,
}

impl UserApi {
    pub fn create_user(&self, req: CreateUserRequest) -> Result<UserResponse, DomainError> {
        // API logic
    }
}
```

## Running the Demo

```bash
# Run the main program
cargo run

# Run tests
cargo test

# Run with output
cargo run 2>&1
```

## Key Concepts

### Separation of Concerns

Each layer has a specific responsibility:

- **Domain**: Business rules
- **Application**: Use cases
- **Infrastructure**: Technical details
- **Interface**: User interaction

### Dependency Inversion

Dependencies point inward:

```
Interface → Application → Domain
Infrastructure → Domain
```

### Testability

Each layer can be tested independently:

```rust
#[test]
fn test_user_validation() {
    let user = User::new(...);
    assert!(user.is_ok());
}

#[test]
fn test_service_create_user() {
    let repo = Arc::new(InMemoryUserRepository::new());
    let service = UserService::new(repo);
    // Test service logic
}
```

### Flexibility

Implementations can be swapped:

```rust
// In-memory for testing
let repo = Arc::new(InMemoryUserRepository::new());

// Database for production
let repo = Arc::new(DatabaseUserRepository::new());
```

## Performance Considerations

### Memory

- Trait objects add minimal overhead
- Arc<Mutex<T>> for shared state
- Efficient HashMap for in-memory storage

### Execution

- Direct function calls
- No virtual dispatch overhead for most operations
- Efficient error handling

## Scalability Patterns

### Adding New Features

1. Add domain entity/logic
2. Add repository methods
3. Add service methods
4. Add API endpoints

### Replacing Infrastructure

```rust
// Swap repository implementation
let repo: Arc<dyn UserRepository> = if use_database {
    Arc::new(DatabaseUserRepository::new())
} else {
    Arc::new(InMemoryUserRepository::new())
};
```

## Error Handling

Domain errors propagate through layers:

```rust
pub enum DomainError {
    InvalidUser(String),
    UserNotFound,
}
```

## Testing

The project includes tests for each layer:

```bash
cargo test
```

Tests verify:
- Domain validation works
- Repository operations work
- Service orchestration works
- API endpoints work

## Further Reading

- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Clean Architecture](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)

## License

MIT
