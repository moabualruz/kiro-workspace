# Java Quarkus Boilerplate

A production-ready Quarkus boilerplate implementing hexagonal architecture (ports and adapters) with Domain-Driven Design (DDD) tactical patterns.

## Architecture

This boilerplate follows **Hexagonal Architecture** principles:

```
src/
├── domain/                  # Core business logic (no dependencies)
│   ├── model/
│   │   ├── entity/         # Domain entities with business logic
│   │   └── valueobject/    # Immutable value objects
│   └── port/               # Repository interfaces (ports)
├── application/            # Use cases and orchestration
│   ├── command/            # CQRS commands
│   ├── dto/                # Data transfer objects
│   └── usecase/            # Application use cases
├── infrastructure/         # External concerns (adapters)
│   └── persistence/
│       ├── entity/         # Panache entities
│       ├── mapper/         # Domain ↔ Persistence mapping
│       └── repository/     # Repository implementations
└── interfaces/             # Entry points (primary adapters)
    └── rest/               # REST resources
```

### Key Principles

- **Domain Layer**: Pure business logic, no framework dependencies
- **Application Layer**: Orchestrates use cases, coordinates domain objects
- **Infrastructure Layer**: Implements technical concerns (database, external APIs)
- **Interfaces Layer**: Handles HTTP requests, delegates to use cases

## Technology Stack

- **Framework**: Quarkus 3.6.4
- **Language**: Java 21
- **ORM**: Hibernate ORM with Panache
- **Database**: PostgreSQL (production), H2 (tests)
- **Dependency Injection**: Quarkus CDI (ArC)
- **Build Tool**: Maven
- **Testing**: JUnit 5, REST Assured
- **Containerization**: Docker

## Features

- ✅ Hexagonal architecture with clear layer separation
- ✅ Domain-Driven Design tactical patterns
- ✅ CQRS-lite pattern (commands and queries)
- ✅ Value objects with validation
- ✅ Repository pattern with Panache
- ✅ RESTful API with proper error handling
- ✅ Comprehensive test coverage
- ✅ Docker support (JVM and native)
- ✅ Database migrations with Hibernate
- ✅ Request validation
- ✅ Global exception handling

## Prerequisites

- Java 21 or higher
- Maven 3.9+
- Docker and Docker Compose (optional)
- PostgreSQL 16+ (if running locally without Docker)

## Getting Started

### 1. Clone or Copy the Boilerplate

```bash
cp -r boilerplates/java-quarkus my-project
cd my-project
```

### 2. Update Project Configuration

Edit `pom.xml` to change:

- `<groupId>` to your organization
- `<artifactId>` to your project name
- `<name>` to your project name

### 3. Run with Docker Compose (Recommended)

```bash
docker-compose up
```

The application will be available at `http://localhost:8080`

### 4. Run Locally

Start PostgreSQL:

```bash
docker run -d \
  --name postgres \
  -e POSTGRES_DB=demo \
  -e POSTGRES_USER=demo \
  -e POSTGRES_PASSWORD=demo \
  -p 5432:5432 \
  postgres:16-alpine
```

Run the application:

```bash
./mvnw quarkus:dev
```

The application will start in dev mode with live reload at `http://localhost:8080`

## Development

### Running Tests

```bash
./mvnw test
```

### Building the Application

```bash
./mvnw package
```

The packaged application will be in `target/quarkus-app/`

### Running in Production Mode

```bash
java -jar target/quarkus-app/quarkus-run.jar
```

### Building Native Image

Requires GraalVM:

```bash
./mvnw package -Pnative
```

Or with Docker:

```bash
docker build -f Dockerfile.native -t my-app-native .
docker run -p 8080:8080 my-app-native
```

## API Endpoints

### Create Task

```bash
POST /api/tasks
Content-Type: application/json

{
  "title": "My Task",
  "description": "Task description"
}
```

### Get Task

```bash
GET /api/tasks/{id}
```

### List All Tasks

```bash
GET /api/tasks
```

### Complete Task

```bash
PUT /api/tasks/{id}/complete
```

### Delete Task

```bash
DELETE /api/tasks/{id}
```

## Configuration

Configuration is in `src/main/resources/application.properties`:

```properties
# HTTP Configuration
quarkus.http.port=8080

# Database Configuration
quarkus.datasource.db-kind=postgresql
quarkus.datasource.username=demo
quarkus.datasource.password=demo
quarkus.datasource.jdbc.url=jdbc:postgresql://localhost:5432/demo

# Hibernate Configuration
quarkus.hibernate-orm.database.generation=update
quarkus.hibernate-orm.log.sql=true
```

### Environment Variables

Override configuration with environment variables:

```bash
QUARKUS_DATASOURCE_JDBC_URL=jdbc:postgresql://prod-db:5432/mydb
QUARKUS_DATASOURCE_USERNAME=produser
QUARKUS_DATASOURCE_PASSWORD=prodpass
```

## Project Structure

### Domain Layer

**Entities** (`domain/model/entity/`):

- Contain business logic and invariants
- Use value objects for properties
- Factory methods for creation

**Value Objects** (`domain/model/valueobject/`):

- Immutable
- Validated in constructor
- Equality by value

**Repository Ports** (`domain/port/`):

- Interfaces defining persistence contracts
- No implementation details

### Application Layer

**Use Cases** (`application/usecase/`):

- Orchestrate domain logic
- Transaction boundaries
- Return DTOs

**Commands** (`application/command/`):

- Immutable command objects
- CQRS pattern

**DTOs** (`application/dto/`):

- Data transfer across boundaries
- Conversion from domain entities

### Infrastructure Layer

**Panache Entities** (`infrastructure/persistence/entity/`):

- JPA entities using Panache
- Database table mapping

**Mappers** (`infrastructure/persistence/mapper/`):

- Convert between domain and persistence models
- Bidirectional mapping

**Repository Adapters** (`infrastructure/persistence/repository/`):

- Implement domain repository ports
- Use Panache for database access

### Interfaces Layer

**REST Resources** (`interfaces/rest/`):

- Handle HTTP requests
- Validate input
- Delegate to use cases
- Return HTTP responses

## Dependency Injection

Quarkus uses CDI (Contexts and Dependency Injection):

```java
@ApplicationScoped
public class CreateTaskUseCase {
    private final TaskRepository taskRepository;

    // Constructor injection
    public CreateTaskUseCase(TaskRepository taskRepository) {
        this.taskRepository = taskRepository;
    }
}
```

All beans are automatically discovered and injected.

## Testing Strategy

### Unit Tests

- Test domain logic in isolation
- No framework dependencies
- Fast execution

### Integration Tests

- Test with real database (H2 in-memory)
- Use `@QuarkusTest` annotation
- Test REST endpoints with REST Assured

Example:

```java
@QuarkusTest
class TaskResourceTest {
    @Test
    void shouldCreateTask() {
        given()
            .contentType(ContentType.JSON)
            .body(new CreateTaskRequest("Title", "Description"))
        .when()
            .post("/api/tasks")
        .then()
            .statusCode(201);
    }
}
```

## Error Handling

Global exception handler maps exceptions to HTTP responses:

- `TaskNotFoundException` → 404 Not Found
- `IllegalArgumentException` → 400 Bad Request
- `IllegalStateException` → 409 Conflict
- Other exceptions → 500 Internal Server Error

## Database Migrations

Hibernate automatically manages schema:

- **Development**: `quarkus.hibernate-orm.database.generation=update`
- **Production**: Use Flyway or Liquibase for controlled migrations

## Docker Support

### JVM Mode (Recommended for Development)

```bash
docker build -t my-app .
docker run -p 8080:8080 my-app
```

### Native Mode (Optimal for Production)

```bash
docker build -f Dockerfile.native -t my-app-native .
docker run -p 8080:8080 my-app-native
```

Native images:

- Start in milliseconds
- Use minimal memory
- Optimal for containers and serverless

## Best Practices

### Domain Layer

- Keep domain logic pure (no framework dependencies)
- Use value objects for validation
- Emit domain events for side effects
- Factory methods for entity creation

### Application Layer

- One use case per operation
- Use `@Transactional` for database operations
- Return DTOs, not domain entities
- Handle exceptions appropriately

### Infrastructure Layer

- Implement domain ports
- Map between domain and persistence models
- Handle technical concerns (caching, logging)

### Interfaces Layer

- Validate input with Bean Validation
- Delegate to use cases immediately
- Return appropriate HTTP status codes
- Use global exception handler

## Extending the Boilerplate

### Adding a New Entity

1. Create domain entity in `domain/model/entity/`
2. Create value objects in `domain/model/valueobject/`
3. Create repository port in `domain/port/`
4. Create Panache entity in `infrastructure/persistence/entity/`
5. Create mapper in `infrastructure/persistence/mapper/`
6. Create repository adapter in `infrastructure/persistence/repository/`
7. Create use cases in `application/usecase/`
8. Create REST resource in `interfaces/rest/`

### Adding External API Integration

1. Create port interface in `domain/port/`
2. Create adapter in `infrastructure/external/`
3. Inject and use in use cases

## Performance Tips

- Use native image for production
- Enable HTTP/2: `quarkus.http.http2=true`
- Configure connection pooling
- Use caching where appropriate
- Monitor with Quarkus metrics

## Resources

- [Quarkus Documentation](https://quarkus.io/guides/)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Domain-Driven Design](https://martinfowler.com/tags/domain%20driven%20design.html)
- [Hibernate Panache Guide](https://quarkus.io/guides/hibernate-orm-panache)

## License

This boilerplate is provided as-is for use in your projects.
