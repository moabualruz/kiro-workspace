# Java Spring Boot Hexagonal Architecture Boilerplate

This boilerplate provides a complete Java Spring Boot application following hexagonal architecture (ports and adapters) principles with Spring Data JPA.

## Architecture Overview

The project is organized into four main layers:

```
src/main/java/com/example/demo/
├── domain/                  # Core business logic (no external dependencies)
│   ├── model/
│   │   ├── entity/         # Entities with business logic
│   │   └── valueobject/    # Immutable value objects
│   └── port/               # Port interfaces (repository contracts)
├── application/             # Use cases and orchestration
│   ├── usecase/            # Use case implementations
│   ├── command/            # Command objects (CQRS)
│   └── dto/                # Data Transfer Objects
├── infrastructure/          # External concerns (adapters)
│   └── persistence/
│       ├── entity/         # JPA entities (separate from domain)
│       ├── mapper/         # Domain ↔ JPA mappers
│       └── repository/     # Repository implementations
└── interfaces/              # Entry points (primary adapters)
    └── rest/               # REST controllers
```

### Layer Responsibilities

- **Domain**: Pure business logic, entities, value objects, and port interfaces. No framework dependencies.
- **Application**: Use cases that orchestrate domain logic. Transaction boundaries.
- **Infrastructure**: Implementations of ports (database, external APIs, etc.). Framework-specific code.
- **Interfaces**: Entry points (REST controllers, CLI, event listeners). HTTP handling.

## Technology Stack

- **Java** 21
- **Spring Boot** 3.2+
- **Spring Data JPA** for persistence
- **PostgreSQL** as database
- **Maven** for build management
- **JUnit 5** for testing
- **H2** for test database
- **Docker** for containerization

## Prerequisites

- JDK 21 or higher
- Maven 3.9+ (or use the wrapper)
- Docker and Docker Compose (optional)

## Getting Started

### 1. Clone or Copy This Boilerplate

```bash
cp -r boilerplates/java-spring-boot/ projects/your-project-name/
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
./mvnw clean install
```

### 5. Run the Application

**Option 1: Using Maven**

```bash
./mvnw spring-boot:run
```

**Option 2: Using Docker Compose**

```bash
docker-compose up
```

This starts:

- Application on port 8080
- PostgreSQL on port 5432

## Project Structure Details

### Domain Layer

**Entities** (`domain/model/entity/`):

- Contain business logic and validation
- Have unique identifiers (value objects)
- Immutable (use builder pattern for modifications)
- No framework annotations

Example: `Task.java`

```java
public class Task {
    private final TaskId id;
    private final TaskTitle title;
    // Business logic
    public Task complete() { ... }
}
```

**Value Objects** (`domain/model/valueobject/`):

- Immutable objects defined by their values
- No identity
- Validation in constructor
- Examples: `TaskId`, `TaskTitle`, `TaskDescription`

**Ports** (`domain/port/`):

- Interfaces defining contracts
- Repository interfaces (output ports)
- No implementations in domain layer

### Application Layer

**Use Cases** (`application/usecase/`):

- Implement business workflows
- Orchestrate domain logic
- Transaction boundaries (`@Transactional`)
- Call repositories through ports
- Return DTOs, not domain entities

Example: `CreateTaskUseCase.java`

```java
@Service
public class CreateTaskUseCase {
    public TaskDto execute(CreateTaskCommand command) {
        Task task = Task.create(...);
        Task saved = taskRepository.save(task);
        return TaskDto.fromDomain(saved);
    }
}
```

**Commands** (`application/command/`):

- Immutable command objects (Java records)
- Represent write operations
- Validated before execution

**DTOs** (`application/dto/`):

- Data Transfer Objects
- Used to transfer data between layers
- Prevent exposing domain entities

### Infrastructure Layer

**JPA Entities** (`infrastructure/persistence/entity/`):

- Separate from domain entities
- JPA/Hibernate annotations
- Mutable for ORM requirements

**Mappers** (`infrastructure/persistence/mapper/`):

- Convert between domain and JPA entities
- Keep domain pure

**Repository Adapters** (`infrastructure/persistence/repository/`):

- Implement domain repository ports
- Use Spring Data JPA
- Handle persistence concerns

### Interfaces Layer

**REST Controllers** (`interfaces/rest/`):

- Handle HTTP requests
- Validate input
- Call use cases
- Map responses to DTOs
- Exception handling

Example: `TaskController.java`

```java
@RestController
@RequestMapping("/api/tasks")
public class TaskController {
    @PostMapping
    public ResponseEntity<TaskDto> createTask(@RequestBody CreateTaskRequest request) {
        // Delegate to use case
    }
}
```

## Example: Task Management

The boilerplate includes a complete example of task management:

### Create a Task

```bash
POST http://localhost:8080/api/tasks
Content-Type: application/json

{
  "title": "Complete project documentation",
  "description": "Write comprehensive README and API docs"
}
```

### Get a Task

```bash
GET http://localhost:8080/api/tasks/{id}
```

### List All Tasks

```bash
GET http://localhost:8080/api/tasks
```

### Complete a Task

```bash
PUT http://localhost:8080/api/tasks/{id}/complete
```

### Delete a Task

```bash
DELETE http://localhost:8080/api/tasks/{id}
```

## Testing

### Run All Tests

```bash
./mvnw test
```

### Test Structure

The boilerplate includes:

**Unit Tests** (`domain/model/entity/`, `domain/model/valueobject/`):

- Test business logic in isolation
- No external dependencies
- Fast execution

**Integration Tests** (`infrastructure/persistence/repository/`):

- Test repository implementations
- Use H2 in-memory database
- `@DataJpaTest` annotation

Example:

```java
@DataJpaTest
@Import({JpaTaskRepositoryAdapter.class, TaskMapper.class})
@ActiveProfiles("test")
class JpaTaskRepositoryAdapterTest {
    // Tests
}
```

## Key Principles

### Dependency Rule

Dependencies point inward:

- **Domain** has no dependencies on other layers
- **Application** depends only on domain
- **Infrastructure** and **Interfaces** depend on application and domain

### Ports and Adapters

- **Ports**: Interfaces defined in domain/application
- **Adapters**: Implementations in infrastructure/interfaces
- Core logic is independent of frameworks and external systems

### CQRS-Lite

- Separate commands (writes) from queries (reads)
- Commands modify state, queries return data
- Simplified CQRS without event sourcing

### Immutability

- Domain entities are immutable (use builder pattern)
- Value objects are immutable
- Commands and DTOs are immutable (Java records)

## Customization

### Adding a New Entity

1. Create domain entity in `domain/model/entity/`
2. Create value objects in `domain/model/valueobject/`
3. Define repository port in `domain/port/`
4. Create use cases in `application/usecase/`
5. Create JPA entity in `infrastructure/persistence/entity/`
6. Create mapper in `infrastructure/persistence/mapper/`
7. Implement repository in `infrastructure/persistence/repository/`
8. Add REST controller in `interfaces/rest/`

### Adding External Service Integration

1. Define service port in `domain/port/`
2. Create adapter in `infrastructure/adapter/`
3. Configure in Spring configuration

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

### Stop Services

```bash
docker-compose down
```

## Configuration

### Application Properties

Located in `src/main/resources/application.yml`:

- Database configuration
- Server port
- Logging levels
- JPA settings

### Environment-Specific Configuration

Create additional profiles:

- `application-dev.yml` for development
- `application-prod.yml` for production

Activate with:

```bash
./mvnw spring-boot:run -Dspring-boot.run.profiles=dev
```

Or with environment variable:

```bash
export SPRING_PROFILES_ACTIVE=dev
./mvnw spring-boot:run
```

## Best Practices

1. **Keep domain pure**: No Spring annotations in domain layer
2. **Use dependency injection**: Let Spring wire adapters to ports
3. **Test through ports**: Mock adapters for unit tests
4. **Validate at boundaries**: Controllers and use cases
5. **Map at boundaries**: Don't expose domain entities in REST responses
6. **Use value objects**: For concepts without identity
7. **Immutability**: Use builder pattern for domain entities
8. **Transaction boundaries**: Use `@Transactional` in use cases

## Common Patterns

### Repository Pattern

```java
// Port (domain)
public interface TaskRepository {
    Task save(Task task);
    Optional<Task> findById(TaskId id);
}

// Adapter (infrastructure)
@Repository
public class JpaTaskRepositoryAdapter implements TaskRepository {
    private final SpringDataTaskRepository springDataRepository;
    private final TaskMapper mapper;
    
    @Override
    public Task save(Task task) {
        TaskJpaEntity entity = mapper.toJpaEntity(task);
        TaskJpaEntity saved = springDataRepository.save(entity);
        return mapper.toDomain(saved);
    }
}
```

### Use Case Pattern

```java
@Service
public class CreateTaskUseCase {
    private final TaskRepository taskRepository;
    
    @Transactional
    public TaskDto execute(CreateTaskCommand command) {
        Task task = Task.create(
            TaskTitle.of(command.title()),
            TaskDescription.of(command.description())
        );
        Task saved = taskRepository.save(task);
        return TaskDto.fromDomain(saved);
    }
}
```

### Value Object Pattern

```java
public class TaskTitle {
    private final String value;
    
    private TaskTitle(String value) {
        this.value = validate(value);
    }
    
    public static TaskTitle of(String value) {
        return new TaskTitle(value);
    }
    
    private String validate(String value) {
        if (value == null || value.trim().isEmpty()) {
            throw new IllegalArgumentException("Title cannot be empty");
        }
        return value.trim();
    }
}
```

## Troubleshooting

### Database Connection Issues

- Ensure PostgreSQL is running
- Check connection string in `application.yml`
- Verify credentials
- Check if port 5432 is available

### Build Failures

- Clean build: `./mvnw clean install`
- Check JDK version: `java -version`
- Update dependencies: `./mvnw dependency:resolve`

### Test Failures

- Check H2 configuration in `application-test.yml`
- Ensure test profile is active
- Check for port conflicts

## Resources

- [Spring Boot Documentation](https://spring.io/projects/spring-boot)
- [Spring Data JPA Documentation](https://spring.io/projects/spring-data-jpa)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Domain-Driven Design](https://martinfowler.com/tags/domain%20driven%20design.html)
- [Clean Architecture](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)

## License

This boilerplate is provided as-is for use in your projects.
