# Spring Boot 3.4 + Kotlin 2.0 Enterprise Modular Monolith Boilerplate

A production-ready, enterprise-grade boilerplate for building modular monolith applications that can evolve into microservices. Built with Spring Boot 3.4, Kotlin 2.0, and Spring Modulith.

## ⚠️ Important: Example Modules

This boilerplate includes **example modules** (`identity` and `orders`) to demonstrate architecture patterns. These are **NOT required** for your project and can be removed.

**What's Required:**

- ✅ `modules/shared/` - Core framework (events, value objects, tenant context)
- ✅ `app/` - Application entry point and configuration

**What's Optional (Examples):**

- 📘 `modules/identity/` - Example authentication/user management module
- 📘 `modules/orders/` - Example business domain module

See [Customizing for Your Project](#-customizing-for-your-project) for removal instructions.

## 🎯 Key Features

### Architecture

- **Modular Monolith by Default**: Fast development with clear module boundaries
- **Microservices Ready**: Same codebase can be deployed as separate services
- **Spring Modulith**: Enforces module boundaries and validates architecture
- **Hexagonal Architecture**: Clean separation of domain, application, infrastructure, and interfaces
- **Event-Driven**: Unified event interface supporting Spring Events (monolith) and Kafka (microservices)

### Multi-Tenancy

- **Schema-per-Tenant**: Isolated data per tenant using PostgreSQL schemas
- **Tenant Context Propagation**: Automatic tenant context across requests, events, and async tasks
- **Tenant-Aware Queries**: Repository methods automatically filter by tenant
- **Header/JWT-based Routing**: Extract tenant ID from `X-Tenant-ID` header or JWT claims

### APIs

- **Dual API Support**: REST (OpenAPI 3.1) and GraphQL
- **GraphQL Persisted Queries**: Security and performance optimization
- **Springdoc OpenAPI**: Interactive API documentation at `/swagger-ui.html`
- **GraphiQL**: GraphQL playground at `/graphiql`

### Security

- **Argon2id Password Hashing**: Industry-standard secure password storage
- **JWT Authentication**: Stateless authentication with configurable expiration
- **RBAC**: Role-based access control
- **MFA Support**: Multi-factor authentication ready
- **WebAuthn Ready**: Passwordless authentication support (optional)

### Observability

- **OpenTelemetry**: Distributed tracing with OTLP exporter
- **Micrometer**: Metrics with Prometheus export
- **Structured Logging**: JSON logs for easy parsing
- **Actuator Endpoints**: Health checks, metrics, and more

### Caching

- **Two-Level Caching**: Caffeine (L1) + Redis (L2)
- **Tenant-Aware Keys**: Cache isolation per tenant

### Database

- **PostgreSQL 16**: Modern relational database
- **Flyway Migrations**: Version-controlled schema changes
- **Multi-Schema Support**: Automatic schema switching per tenant
- **Connection Pooling**: HikariCP for optimal performance

### Testing

- **Testcontainers**: Integration tests with real databases
- **Mode-Aware Tests**: Unit tests in monolith mode, integration tests in microservices mode
- **Spring Modulith Tests**: Verify module boundaries and architecture

## 📁 Project Structure

```
kotlin-spring-boot-enterprise/
├── modules/                      # Modular structure
│   ├── shared/                   # ✅ REQUIRED - Shared kernel
│   │   └── src/main/kotlin/
│   │       └── com/example/shared/
│   │           ├── events/       # Domain events
│   │           ├── types/        # Value objects
│   │           └── tenant/       # Tenant context
│   ├── identity/                 # 📘 EXAMPLE - Identity module
│   │   └── src/main/kotlin/
│   │       └── com/example/identity/
│   │           ├── domain/       # User entity, events
│   │           ├── application/  # Use cases
│   │           ├── infrastructure/ # Repositories
│   │           └── interfaces/   # REST & GraphQL controllers
│   └── orders/                   # 📘 EXAMPLE - Orders module
│       └── src/main/kotlin/
│           └── com/example/orders/
│               ├── domain/       # Order entity, events
│               ├── application/  # Use cases, event handlers
│               └── infrastructure/
├── app/                          # ✅ REQUIRED - Application entry point
│   └── src/
│       ├── main/
│       │   ├── kotlin/
│       │   │   └── com/example/
│       │   │       ├── Application.kt
│       │   │       └── config/   # Configuration classes
│       │   └── resources/
│       │       ├── application.yml
│       │       ├── application-local.yml
│       │       ├── application-prod.yml
│       │       ├── db/migration/ # Flyway migrations
│       │       └── graphql/      # GraphQL schemas
│       └── test/                 # Tests
├── docker-compose.yml            # Monolith mode
├── docker-compose.microservices.yml
├── Dockerfile.monolith
├── Dockerfile.service
└── build.gradle.kts
```

### Module Types

**✅ Required Modules:**

- `modules/shared/` - Core framework components (events, value objects, tenant context)
- `app/` - Application entry point and infrastructure configuration

**📘 Example Modules (Can be removed/replaced):**

- `modules/identity/` - Demonstrates authentication, user management, and security patterns
- `modules/orders/` - Demonstrates business domain, inter-module communication, and event handling

**💡 Your Custom Modules:**

- Replace example modules with your own business domains
- Follow the same hexagonal architecture pattern
- Use the shared kernel for common functionality

## 🚀 Quick Start

### Prerequisites

- JDK 21+
- Docker & Docker Compose
- Gradle 8.11+ (or use included wrapper)

### 1. Start Infrastructure

For local development (monolith mode):

```bash
docker-compose up -d
```

For microservices mode:

```bash
docker-compose -f docker-compose.microservices.yml up -d
```

### 2. Run Application

```bash
./gradlew :app:bootRun
```

The application will start on `http://localhost:8080`

### 3. Access APIs

- **REST API**: <http://localhost:8080/api/v1/users>
- **Swagger UI**: <http://localhost:8080/swagger-ui.html>
- **GraphQL**: <http://localhost:8080/graphql>
- **GraphiQL**: <http://localhost:8080/graphiql>
- **Actuator**: <http://localhost:8080/actuator>

### 4. Test with Tenant Header

```bash
# Create a user
curl -X POST http://localhost:8080/api/v1/users \
  -H "Content-Type: application/json" \
  -H "X-Tenant-ID: tenant-1" \
  -d '{
    "email": "user@example.com",
    "password": "SecurePassword123!",
    "roles": ["USER"]
  }'

# List users for tenant
curl http://localhost:8080/api/v1/users \
  -H "X-Tenant-ID: tenant-1"
```

## 🔄 Deployment Modes

### Monolith Mode (Default)

**When to use:**

- Local development (faster startup, easier debugging)
- CI/CD pipelines (faster test execution)
- Unit and component tests
- Small to medium applications
- Early-stage products

**Characteristics:**

- All modules run in single JVM process
- Inter-module communication via Spring Events (in-process)
- Startup time: ~5-10 seconds
- Memory usage: ~500MB-1GB
- Single log stream
- Breakpoints work across all modules

**Configuration:**

```yaml
app:
  deployment-mode: monolith
  event-bus: spring-events
```

### Microservices Mode

**When to use:**

- Production deployment (independent scaling)
- Staging environment (production-like testing)
- Load testing (test individual service scaling)
- Large applications with multiple teams

**Characteristics:**

- Each module runs as separate process/container
- Inter-module communication via Kafka (asynchronous)
- Independent scaling and deployment
- Fault isolation
- Distributed tracing required

**Configuration:**

```yaml
app:
  deployment-mode: microservices
  event-bus: kafka
```

## 🧪 Testing

### Run All Tests

```bash
./gradlew test
```

### Run Module Tests

```bash
./gradlew :modules:identity:test
```

### Run Integration Tests

```bash
./gradlew :app:test --tests "*IntegrationTest"
```

### Verify Module Boundaries

```bash
./gradlew :app:test --tests "ModulithTests"
```

## 🏗️ Building

### Build JAR

```bash
./gradlew :app:bootJar
```

### Build Docker Image (Monolith)

```bash
docker build -f Dockerfile.monolith -t enterprise-app:latest .
```

### Build Docker Image (Service)

```bash
docker build -f Dockerfile.service --build-arg MODULE_NAME=identity -t identity-service:latest .
```

## 📊 Observability

### Metrics

- Prometheus metrics: <http://localhost:8080/actuator/prometheus>
- Application metrics: <http://localhost:8080/actuator/metrics>

### Tracing

- Jaeger UI: <http://localhost:16686>
- Traces exported via OTLP to OpenTelemetry Collector

### Health Checks

- Health endpoint: <http://localhost:8080/actuator/health>
- Liveness: <http://localhost:8080/actuator/health/liveness>
- Readiness: <http://localhost:8080/actuator/health/readiness>

## 🔐 Security

### Password Hashing

Uses Argon2id with configurable parameters:

```yaml
app:
  security:
    argon2:
      iterations: 10
      memory: 65536
      parallelism: 1
```

### JWT Configuration

```yaml
app:
  security:
    jwt:
      secret: change-this-secret-in-production
      expiration: 86400000  # 24 hours
```

**⚠️ Important**: Change the JWT secret in production!

## 🗄️ Database

### Multi-Tenant Schema Management

Each tenant gets its own schema:

```sql
-- Tenant 1
CREATE SCHEMA tenant_1;
-- Tenant 2
CREATE SCHEMA tenant_2;
```

### Migrations

Flyway migrations are applied to all tenant schemas automatically.

Add new migrations in `app/src/main/resources/db/migration/`:

```
V1__initial_schema.sql
V2__add_user_preferences.sql
```

### Manual Schema Creation

```sql
CREATE SCHEMA tenant_new;
SET search_path TO tenant_new;
-- Run migrations
```

## 🎨 Customizing for Your Project

### Option 1: Start Fresh (Remove Examples)

If you want to start with a clean slate:

1. **Remove example modules:**

```bash
rm -rf modules/identity modules/orders
```

2. **Update `settings.gradle.kts`:**

```kotlin
rootProject.name = "your-app-name"

include("modules:shared")
// Remove: include("modules:identity")
// Remove: include("modules:orders")
include("app")
```

3. **Update `app/build.gradle.kts`:**

```kotlin
dependencies {
    implementation(project(":modules:shared"))
    // Remove: implementation(project(":modules:identity"))
    // Remove: implementation(project(":modules:orders"))
    // ... rest of dependencies
}
```

4. **Clean up migrations:**

```bash
# Remove example tables from V1__initial_schema.sql
# Keep only the structure you need
```

5. **Update GraphQL schema:**

```bash
# Remove or modify app/src/main/resources/graphql/schema.graphqls
```

### Option 2: Keep Examples as Reference

Keep the example modules to learn from, then add your own:

1. **Study the examples:**
   - `identity/` - Authentication, security, user management patterns
   - `orders/` - Business domain, event-driven communication

2. **Add your modules alongside:**

```bash
mkdir -p modules/your-module/src/main/kotlin/com/example/yourmodule
```

3. **Reference example patterns when building your modules**

### Adding New Modules

1. **Create module directory:**

```bash
mkdir -p modules/new-module/src/main/kotlin/com/example/newmodule
```

2. **Add to `settings.gradle.kts`:**

```kotlin
include("modules:new-module")
```

3. **Create `build.gradle.kts` in module:**

```kotlin
plugins {
    kotlin("jvm")
    kotlin("plugin.spring")
    kotlin("plugin.jpa")  // If using JPA
}

dependencies {
    implementation(project(":modules:shared"))
    
    // Add Spring Boot starters as needed
    implementation("org.springframework.boot:spring-boot-starter-web")
    implementation("org.springframework.boot:spring-boot-starter-data-jpa")
    // ... other dependencies
}
```

4. **Follow hexagonal architecture:**

```
newmodule/
├── domain/           # Entities, value objects, domain events
│   ├── YourEntity.kt
│   ├── YourEvent.kt
│   └── YourValueObject.kt
├── application/      # Use cases, command handlers, event handlers
│   ├── YourUseCase.kt
│   └── YourEventHandler.kt
├── infrastructure/   # Repositories, external service adapters
│   └── YourRepository.kt
└── interfaces/       # REST controllers, GraphQL resolvers
    ├── rest/
    │   └── YourController.kt
    └── graphql/
        └── YourGraphQLController.kt
```

5. **Add to app dependencies:**

```kotlin
// In app/build.gradle.kts
dependencies {
    implementation(project(":modules:new-module"))
    // ...
}
```

6. **Create database migrations:**

```sql
-- app/src/main/resources/db/migration/V2__add_your_module.sql
CREATE TABLE your_table (
    id VARCHAR(255) PRIMARY KEY,
    tenant_id VARCHAR(255) NOT NULL,
    -- your columns
);
```

### Example Module Purposes

**Identity Module (`modules/identity/`):**

- Shows authentication and authorization patterns
- Demonstrates Argon2id password hashing
- Examples of JWT-ready user management
- Multi-factor authentication structure
- Tenant-aware user isolation

**Orders Module (`modules/orders/`):**

- Shows business domain modeling
- Demonstrates inter-module event communication
- Examples of event handlers listening to other modules
- Money value object usage
- Tenant-aware business entities

**When to Remove Examples:**

- ✅ You don't need authentication (using external auth service)
- ✅ You want a completely clean start
- ✅ Your domain is very different from the examples

**When to Keep Examples:**

- ✅ You need authentication in your app
- ✅ You want to learn the patterns
- ✅ You're building a similar domain
- ✅ You want reference implementations

## 📚 Additional Documentation

- **[FRAMEWORK.md](FRAMEWORK.md)** - ⭐ **READ FIRST**: Explains what's required vs what's an example
- [MIGRATION.md](MIGRATION.md) - Guide for migrating from monolith to microservices
- [Spring Modulith Documentation](https://spring.io/projects/spring-modulith)
- [Spring Boot Documentation](https://docs.spring.io/spring-boot/docs/current/reference/html/)

## 🤝 Contributing

1. Follow the existing module structure
2. Write tests for new features
3. Verify module boundaries with `ModulithTests`
4. Update documentation

## 📝 License

This boilerplate is provided as-is for use in your projects.

## 🔗 Related Resources

- [Spring Boot 3.4 Release Notes](https://github.com/spring-projects/spring-boot/wiki/Spring-Boot-3.4-Release-Notes)
- [Kotlin 2.0 Release](https://kotlinlang.org/docs/whatsnew20.html)
- [Spring Modulith](https://spring.io/projects/spring-modulith)
- [OpenTelemetry](https://opentelemetry.io/)
- [Testcontainers](https://www.testcontainers.org/)
