# Kotlin Spring Boot Hexagonal Architecture Boilerplate

This boilerplate provides a complete Kotlin Spring Boot application following hexagonal architecture (ports and adapters) principles.

## Architecture Overview

The project is organized into four main layers:

```
src/main/kotlin/com/example/demo/
├── domain/              # Core business logic (no external dependencies)
│   ├── model/          # Entities and value objects
│   ├── port/           # Port interfaces (contracts)
│   └── service/        # Domain services
├── application/         # Use cases and orchestration
│   ├── usecase/        # Use case implementations
│   ├── command/        # Command objects (CQRS)
│   └── query/          # Query objects (CQRS)
├── infrastructure/      # External concerns (adapters)
│   ├── persistence/    # Database implementations
│   ├── config/         # Spring configuration
│   └── exception/      # Exception handling
└── interfaces/          # Entry points (primary adapters)
    └── rest/           # REST controllers
```

### Layer Responsibilities

- **Domain**: Pure business logic, entities, value objects, and port interfaces
- **Application**: Use cases that orchestrate domain logic
- **Infrastructure**: Implementations of ports (database, external APIs, etc.)
- **Interfaces**: Entry points (REST controllers, CLI, event listeners)

## Technology Stack

- **Kotlin** 1.9+
- **Spring Boot** 3.2+
- **Spring Data JPA** for persistence
- **PostgreSQL** as database
- **Gradle** with Kotlin DSL for build
- **Docker** for containerization

## Prerequisites

- JDK 17 or higher
- Gradle 8.0+ (or use the wrapper)
- Docker and Docker Compose (optional)

## Getting Started

### 1. Clone or Copy This Boilerplate

```bash
cp -r boilerplates/kotlin-spring-boot/ projects/your-project-name/
cd projects/your-project-name/
```

### 2. Update Package Names

Replace `com.example.demo` with your package name throughout the project.

### 3. Configure Database

Edit `src/main/resources/application.yml`:

```yaml
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/yourdb
    username: your_username
    password: your_password
```

### 4. Build the Project

```bash
./gradlew build
```

### 5. Run the Application

```bash
./gradlew bootRun
```

Or with Docker:

```bash
docker-compose up
```

## Project Structure Details

### Domain Layer

**Entities** (`domain/model/entity/`):

- Contain business logic and validation
- Have unique identifiers
- Emit domain events when state changes

**Value Objects** (`domain/model/valueobject/`):

- Immutable objects defined by their values
- No identity
- Validation in constructor

**Ports** (`domain/port/`):

- Interfaces defining contracts
- Input ports: Use case interfaces
- Output ports: Repository interfaces, external service interfaces

**Domain Services** (`domain/service/`):

- Stateless operations
- Coordinate multiple entities
- Complex business logic that doesn't belong to a single entity

### Application Layer

**Use Cases** (`application/usecase/`):

- Implement input ports
- Orchestrate domain logic
- Transaction boundaries
- Call output ports (repositories, external services)

**Commands** (`application/command/`):

- Immutable command objects
- Represent write operations
- Validated before execution

**Queries** (`application/query/`):

- Immutable query objects
- Represent read operations
- Return DTOs

### Infrastructure Layer

**Persistence** (`infrastructure/persistence/`):

- JPA entities (separate from domain entities)
- Repository implementations
- Entity mappers (domain ↔ JPA)

**Configuration** (`infrastructure/config/`):

- Spring Bean configurations
- Dependency injection setup

### Interfaces Layer

**REST Controllers** (`interfaces/rest/`):

- Handle HTTP requests
- Validate input
- Call use cases
- Map responses to DTOs

## Example: Product Management

The boilerplate includes a complete example of product management:

### Create a Product

```bash
POST /api/products
Content-Type: application/json

{
  "name": "Example Product",
  "price": 29.99,
  "sku": "PROD-001"
}
```

### Get a Product

```bash
GET /api/products/{id}
```

### List All Products

```bash
GET /api/products
```

## Testing

Run all tests:

```bash
./gradlew test
```

The boilerplate includes:

- Unit tests for domain logic
- Integration tests for repositories
- API tests for controllers

## Key Principles

### Dependency Rule

Dependencies point inward:

- Domain has no dependencies on other layers
- Application depends only on domain
- Infrastructure and interfaces depend on application and domain

### Ports and Adapters

- **Ports**: Interfaces defined in domain/application
- **Adapters**: Implementations in infrastructure/interfaces
- Core logic is independent of frameworks and external systems

### CQRS-Lite

- Separate commands (writes) from queries (reads)
- Commands modify state, queries return data
- Simplified CQRS without event sourcing

## Customization

### Adding a New Entity

1. Create domain entity in `domain/model/entity/`
2. Create value objects in `domain/model/valueobject/`
3. Define repository port in `domain/port/`
4. Create use cases in `application/usecase/`
5. Implement repository in `infrastructure/persistence/`
6. Add REST controller in `interfaces/rest/`

### Adding External Service Integration

1. Define service port in `domain/port/`
2. Create adapter in `infrastructure/adapter/`
3. Configure in `infrastructure/config/`

## Docker Support

### Build Docker Image

```bash
docker build -t your-app-name .
```

### Run with Docker Compose

```bash
docker-compose up
```

This starts:

- Application on port 8080
- PostgreSQL on port 5432

## Configuration

### Application Properties

Located in `src/main/resources/application.yml`:

- Database configuration
- Server port
- Logging levels
- JPA settings

### Environment-Specific Configuration

- `application-dev.yml` for development
- `application-prod.yml` for production

Activate with:

```bash
./gradlew bootRun --args='--spring.profiles.active=dev'
```

## Best Practices

1. **Keep domain pure**: No Spring annotations in domain layer
2. **Use dependency injection**: Let Spring wire adapters to ports
3. **Test through ports**: Mock adapters for unit tests
4. **Validate at boundaries**: Controllers and use cases
5. **Map at boundaries**: Don't expose domain entities in REST responses
6. **Use value objects**: For concepts without identity
7. **Emit domain events**: For cross-aggregate communication

## Common Patterns

### Repository Pattern

```kotlin
// Port (domain)
interface ProductRepository {
    fun save(product: Product): Product
    fun findById(id: ProductId): Product?
}

// Adapter (infrastructure)
@Repository
class JpaProductRepository(
    private val jpaRepository: SpringDataProductRepository
) : ProductRepository {
    override fun save(product: Product): Product {
        val entity = product.toJpaEntity()
        return jpaRepository.save(entity).toDomain()
    }
}
```

### Use Case Pattern

```kotlin
// Port (application)
interface CreateProductUseCase {
    fun execute(command: CreateProductCommand): ProductDto
}

// Implementation (application)
@Service
class CreateProductService(
    private val productRepository: ProductRepository
) : CreateProductUseCase {
    @Transactional
    override fun execute(command: CreateProductCommand): ProductDto {
        val product = Product.create(
            name = ProductName(command.name),
            price = Money(command.price),
            sku = SKU(command.sku)
        )
        val saved = productRepository.save(product)
        return ProductDto.from(saved)
    }
}
```

## Troubleshooting

### Database Connection Issues

- Ensure PostgreSQL is running
- Check connection string in `application.yml`
- Verify credentials

### Build Failures

- Clean build: `./gradlew clean build`
- Check JDK version: `java -version`
- Update dependencies: `./gradlew dependencies --refresh-dependencies`

## Resources

- [Spring Boot Documentation](https://spring.io/projects/spring-boot)
- [Kotlin Documentation](https://kotlinlang.org/docs/home.html)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Domain-Driven Design](https://martinfowler.com/tags/domain%20driven%20design.html)

## License

This boilerplate is provided as-is for use in your projects.
