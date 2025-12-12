# Kotlin Ktor Hexagonal Architecture Boilerplate

A production-ready Kotlin Ktor boilerplate implementing hexagonal architecture (ports and adapters pattern) with clean separation of concerns.

## Technology Stack

- **Framework**: Ktor 3.0
- **Language**: Kotlin 2.0+
- **Database**: PostgreSQL with Exposed ORM
- **Dependency Injection**: Koin
- **Build Tool**: Gradle (Kotlin DSL)
- **Testing**: JUnit 5, MockK, Ktor Test
- **Serialization**: kotlinx.serialization
- **Logging**: SLF4J with Logback

## Architecture Overview

This boilerplate follows hexagonal architecture with four main layers:

```
src/
├── domain/              # Core business logic (framework-agnostic)
│   ├── entities/        # Business entities with behavior
│   ├── valueobjects/    # Immutable value objects
│   ├── repositories/    # Repository interfaces (ports)
│   └── services/        # Domain services
├── application/         # Use cases and orchestration
│   ├── usecases/        # Application use cases
│   ├── commands/        # Command objects
│   └── ports/           # Application ports
├── infrastructure/      # External concerns (adapters)
│   ├── persistence/     # Database implementations
│   ├── config/          # Configuration
│   └── di/              # Dependency injection modules
└── interfaces/          # Entry points (primary adapters)
    └── http/            # REST API controllers
```

### Dependency Rules

- **Domain** depends on nothing (pure Kotlin)
- **Application** depends only on Domain
- **Infrastructure** depends on Domain and Application
- **Interfaces** depends on Application

## Project Structure

```
kotlin-ktor/
├── src/
│   ├── main/
│   │   ├── kotlin/
│   │   │   └── com/example/
│   │   │       ├── domain/
│   │   │       │   ├── entities/
│   │   │       │   │   └── Task.kt
│   │   │       │   ├── valueobjects/
│   │   │       │   │   ├── TaskId.kt
│   │   │       │   │   └── TaskStatus.kt
│   │   │       │   └── repositories/
│   │   │       │       └── TaskRepository.kt
│   │   │       ├── application/
│   │   │       │   ├── usecases/
│   │   │       │   │   ├── CreateTaskUseCase.kt
│   │   │       │   │   ├── GetTaskUseCase.kt
│   │   │       │   │   └── ListTasksUseCase.kt
│   │   │       │   └── dto/
│   │   │       │       ├── CreateTaskRequest.kt
│   │   │       │       └── TaskResponse.kt
│   │   │       ├── infrastructure/
│   │   │       │   ├── persistence/
│   │   │       │   │   ├── TaskRepositoryImpl.kt
│   │   │       │   │   ├── TaskTable.kt
│   │   │       │   │   └── DatabaseFactory.kt
│   │   │       │   ├── config/
│   │   │       │   │   └── AppConfig.kt
│   │   │       │   └── di/
│   │   │       │       └── AppModule.kt
│   │   │       ├── interfaces/
│   │   │       │   └── http/
│   │   │       │       ├── TaskRoutes.kt
│   │   │       │       └── ErrorHandling.kt
│   │   │       └── Application.kt
│   │   └── resources/
│   │       ├── application.conf
│   │       └── logback.xml
│   └── test/
│       └── kotlin/
│           └── com/example/
│               ├── domain/
│               │   └── entities/
│               │       └── TaskTest.kt
│               ├── application/
│               │   └── usecases/
│               │       └── CreateTaskUseCaseTest.kt
│               └── interfaces/
│                   └── http/
│                       └── TaskRoutesTest.kt
├── build.gradle.kts
├── settings.gradle.kts
├── gradle.properties
├── Dockerfile
├── docker-compose.yml
└── README.md
```

## Getting Started

### Prerequisites

- JDK 17 or higher
- Docker and Docker Compose (for database)
- Gradle 8.0+ (or use the wrapper)

### Setup

1. **Clone or copy this boilerplate**

2. **Start the database**

   ```bash
   docker-compose up -d
   ```

3. **Run the application**

   ```bash
   ./gradlew run
   ```

4. **Run tests**

   ```bash
   ./gradlew test
   ```

### Configuration

Edit `src/main/resources/application.conf`:

```hocon
ktor {
    deployment {
        port = 8080
        port = ${?PORT}
    }
    application {
        modules = [ com.example.ApplicationKt.module ]
    }
}

database {
    url = "jdbc:postgresql://localhost:5432/ktordb"
    url = ${?DATABASE_URL}
    driver = "org.postgresql.Driver"
    user = "postgres"
    user = ${?DATABASE_USER}
    password = "postgres"
    password = ${?DATABASE_PASSWORD}
}
```

## API Endpoints

### Tasks API

- **POST /tasks** - Create a new task

  ```json
  {
    "title": "Complete project",
    "description": "Finish the Ktor boilerplate"
  }
  ```

- **GET /tasks/{id}** - Get a task by ID

  ```json
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Complete project",
    "description": "Finish the Ktor boilerplate",
    "status": "PENDING",
    "createdAt": "2024-11-15T10:30:00Z"
  }
  ```

- **GET /tasks** - List all tasks

  ```json
  [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "title": "Complete project",
      "description": "Finish the Ktor boilerplate",
      "status": "PENDING",
      "createdAt": "2024-11-15T10:30:00Z"
    }
  ]
  ```

- **PUT /tasks/{id}/complete** - Mark task as completed

- **DELETE /tasks/{id}** - Delete a task

## Testing Strategy

### Unit Tests

Test domain entities and use cases in isolation:

```kotlin
class CreateTaskUseCaseTest {
    @Test
    fun `should create task with valid data`() {
        // Arrange
        val repository = mockk<TaskRepository>()
        val useCase = CreateTaskUseCase(repository)
        
        // Act & Assert
        // ...
    }
}
```

### Integration Tests

Test HTTP routes with in-memory database:

```kotlin
class TaskRoutesTest {
    @Test
    fun `POST tasks should create new task`() = testApplication {
        // Setup test application
        // Make request
        // Assert response
    }
}
```

## Docker Support

### Build Docker Image

```bash
docker build -t kotlin-ktor-app .
```

### Run with Docker Compose

```bash
docker-compose up
```

This starts both the application and PostgreSQL database.

## Key Design Patterns

### Repository Pattern

Abstracts data access behind interfaces defined in the domain layer.

### Use Case Pattern

Each use case represents a single business operation with clear inputs and outputs.

### Dependency Injection

Koin provides lightweight DI without reflection overhead.

### Value Objects

Immutable objects that represent domain concepts (TaskId, TaskStatus).

### Domain Events

(Optional) Emit events when important domain changes occur.

## Adding New Features

### 1. Define Domain Entity

```kotlin
// domain/entities/YourEntity.kt
data class YourEntity(
    val id: YourEntityId,
    val name: String
) {
    fun doSomething(): YourEntity {
        // Business logic here
        return copy(/* updated fields */)
    }
}
```

### 2. Create Repository Interface

```kotlin
// domain/repositories/YourEntityRepository.kt
interface YourEntityRepository {
    suspend fun save(entity: YourEntity): YourEntity
    suspend fun findById(id: YourEntityId): YourEntity?
}
```

### 3. Implement Use Case

```kotlin
// application/usecases/YourUseCase.kt
class YourUseCase(
    private val repository: YourEntityRepository
) {
    suspend fun execute(request: YourRequest): YourResponse {
        // Orchestrate domain logic
        return YourResponse(/* ... */)
    }
}
```

### 4. Implement Repository

```kotlin
// infrastructure/persistence/YourEntityRepositoryImpl.kt
class YourEntityRepositoryImpl : YourEntityRepository {
    override suspend fun save(entity: YourEntity): YourEntity {
        // Database operations using Exposed
    }
}
```

### 5. Add HTTP Routes

```kotlin
// interfaces/http/YourRoutes.kt
fun Route.yourRoutes(useCase: YourUseCase) {
    route("/your-resource") {
        post {
            val request = call.receive<YourRequest>()
            val response = useCase.execute(request)
            call.respond(HttpStatusCode.Created, response)
        }
    }
}
```

### 6. Register in DI Container

```kotlin
// infrastructure/di/AppModule.kt
val appModule = module {
    single<YourEntityRepository> { YourEntityRepositoryImpl() }
    single { YourUseCase(get()) }
}
```

## Best Practices

1. **Keep domain pure** - No framework dependencies in domain layer
2. **Use value objects** - Wrap primitives in meaningful types
3. **Test through ports** - Test use cases without infrastructure
4. **Fail fast** - Validate at boundaries (HTTP layer)
5. **Use coroutines** - Leverage Kotlin's async capabilities
6. **Handle errors gracefully** - Use Result types or custom exceptions
7. **Log appropriately** - Structured logging with context
8. **Version your API** - Plan for API evolution

## Common Pitfalls

- ❌ Putting business logic in controllers
- ❌ Domain entities depending on infrastructure
- ❌ Skipping validation at boundaries
- ❌ Not using transactions for multi-step operations
- ❌ Exposing internal domain models as API responses

## Resources

- [Ktor Documentation](https://ktor.io/docs/)
- [Exposed Documentation](https://github.com/JetBrains/Exposed)
- [Koin Documentation](https://insert-koin.io/)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Kotlin Coroutines](https://kotlinlang.org/docs/coroutines-overview.html)

## License

MIT License - feel free to use this boilerplate for your projects.
