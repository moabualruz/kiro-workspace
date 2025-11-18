# Project Folder Structure Standards

This directory contains standardized folder structure documentation for different technology stacks and frameworks. These structures provide a foundation for organizing code in a consistent, scalable, and maintainable way.

## Available Structures

### Backend Frameworks

- **[Rust/Axum](./rust-axum.md)** - Async web framework for Rust
- **[TypeScript/NestJS](./typescript-nestjs.md)** - Progressive Node.js framework
- **[Python/FastAPI](./python-fastapi.md)** - Modern Python web framework
- **[Kotlin/Spring Boot](./kotlin-spring-boot.md)** - Enterprise Java framework
- **[Go/Gin](./go-gin.md)** - Lightweight Go web framework

## Common Principles

All project structures follow these core principles:

### 1. Layered Architecture

Projects are organized into distinct layers:

- **Presentation Layer**: Controllers/Handlers - HTTP request handling
- **Business Logic Layer**: Services - Domain logic and operations
- **Data Access Layer**: Repositories - Database operations
- **Models/Entities**: Domain objects and data structures

### 2. Separation of Concerns

Each module has a specific responsibility:

- Controllers handle HTTP concerns
- Services handle business logic
- Repositories handle data access
- Models represent domain concepts

### 3. Modularity

Code is organized into logical modules:

- Feature-based organization (users, orders, etc.)
- Clear module boundaries
- Minimal cross-module dependencies

### 4. Testability

Structure supports easy testing:

- Unit tests for services and repositories
- Integration tests for controllers
- Test fixtures and factories
- Isolated test environments

### 5. Scalability

Structure supports growing projects:

- Easy to add new features
- Clear patterns for new modules
- Consistent organization
- Minimal refactoring needed

## Naming Conventions

### File Naming

- **Controllers/Handlers**: `{resource}.controller.ts`, `{resource}_handler.go`
- **Services**: `{resource}.service.ts`, `{resource}_service.go`
- **Repositories**: `{resource}.repository.ts`, `{resource}_repository.go`
- **Models/Entities**: `{resource}.entity.ts`, `{resource}.go`
- **DTOs**: `{action}-{resource}.dto.ts`, `{resource}_dto.go`
- **Tests**: `{module}.spec.ts`, `{module}_test.go`

### Class/Type Naming

- **Classes**: `PascalCase` (e.g., `UserService`, `CreateUserDto`)
- **Functions**: `camelCase` (e.g., `createUser()`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_USERS`)
- **Variables**: `camelCase` (e.g., `userName`)

### Folder Naming

- **Folders**: `lowercase` or `kebab-case` (e.g., `user-service`, `dto`)
- **Packages**: `lowercase` (e.g., `com.example.app.service`)

## Directory Structure Template

```
project-root/
├── src/                        # Source code
│   ├── config/                 # Configuration
│   ├── models/                 # Domain models
│   ├── handlers/               # HTTP handlers/controllers
│   ├── services/               # Business logic
│   ├── repositories/           # Data access
│   ├── middleware/             # Middleware/interceptors
│   ├── utils/                  # Utilities
│   └── main.{ext}              # Entry point
├── tests/                      # Tests
│   ├── unit/                   # Unit tests
│   ├── integration/            # Integration tests
│   └── fixtures/               # Test data
├── migrations/                 # Database migrations
├── docker/                     # Docker configuration
├── .env.example                # Environment template
├── README.md                   # Documentation
└── [config-files]              # Language-specific configs
```

## When to Use Each Structure

### Rust/Axum

- High-performance APIs
- Systems programming
- Memory-safe concurrent applications
- Microservices requiring extreme performance

### TypeScript/NestJS

- Enterprise Node.js applications
- Full-featured web frameworks
- Team-based development
- Strong typing requirements

### Python/FastAPI

- Rapid API development
- Data science integration
- Machine learning pipelines
- Async Python applications

### Kotlin/Spring Boot

- Enterprise Java applications
- Existing Spring ecosystem
- JVM-based systems
- Large team projects

### Go/Gin

- Microservices
- Cloud-native applications
- High-concurrency systems
- Simple, fast APIs

## Customization

These structures are templates. Customize them based on:

- **Project Size**: Smaller projects may not need all layers
- **Team Size**: Larger teams benefit from more structure
- **Domain Complexity**: Complex domains may need additional layers
- **Performance Requirements**: Some structures optimize for different concerns
- **Organizational Standards**: Follow your organization's conventions

## Best Practices

1. **Consistency**: Use the same structure across all projects
2. **Documentation**: Document any deviations from the standard
3. **Evolution**: Refactor structure as project grows
4. **Testing**: Maintain test structure alongside source structure
5. **Naming**: Follow naming conventions consistently
6. **Dependencies**: Minimize cross-layer dependencies
7. **Configuration**: Externalize configuration from code

## Adding New Structures

To add a new project structure:

1. Create a new markdown file: `{language}-{framework}.md`
2. Follow the template structure
3. Include directory layout with descriptions
4. Document naming conventions
5. Explain key principles
6. List typical dependencies
7. Add to this README

## References

- [Clean Architecture](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Domain-Driven Design](https://www.domainlanguage.com/ddd/)
- [SOLID Principles](https://en.wikipedia.org/wiki/SOLID)
