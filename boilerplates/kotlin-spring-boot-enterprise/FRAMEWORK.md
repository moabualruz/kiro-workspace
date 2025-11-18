# Framework vs Examples

This document clarifies what is **required framework code** versus **optional example code** in this boilerplate.

## 🎯 Core Framework (Required)

These components form the foundation and should be kept in all projects:

### 1. Shared Module (`modules/shared/`)

**Purpose**: Domain-agnostic components used across all modules

**Contents**:

- `events/` - Domain event interfaces and base classes
- `types/` - Reusable value objects (Email, Money, PhoneNumber, etc.)
- `tenant/` - Multi-tenant context management

**Why Required**: Provides common abstractions that any business module will need.

### 2. Application Module (`app/`)

**Purpose**: Application entry point and infrastructure configuration

**Contents**:

- `Application.kt` - Spring Boot main class with @Modulith annotation
- `config/` - Infrastructure configuration (multi-tenancy, web, security, etc.)
- `resources/application.yml` - Configuration files
- `resources/db/migration/` - Database migrations (customize for your schema)
- `resources/graphql/` - GraphQL schemas (customize for your API)

**Why Required**: Bootstraps the application and wires together all modules.

### 3. Build Configuration

**Required Files**:

- `build.gradle.kts` - Root build configuration
- `settings.gradle.kts` - Module declarations
- `modules/shared/build.gradle.kts` - Shared module dependencies
- `app/build.gradle.kts` - Application dependencies

**Why Required**: Defines project structure and dependencies.

### 4. Infrastructure Files

**Required Files**:

- `docker-compose.yml` - Local development infrastructure
- `docker-compose.microservices.yml` - Microservices mode infrastructure
- `Dockerfile.monolith` - Monolith deployment
- `Dockerfile.service` - Microservices deployment template
- `otel-collector-config.yaml` - OpenTelemetry configuration

**Why Required**: Enables running and deploying the application.

## 📘 Example Modules (Optional)

These modules demonstrate patterns but are NOT required for your project:

### 1. Identity Module (`modules/identity/`)

**Purpose**: Demonstrates authentication, user management, and security patterns

**What It Shows**:

- User entity with multi-tenant isolation
- Argon2id password hashing
- JWT-ready user management
- REST and GraphQL API implementations
- Domain events (UserCreatedEvent)
- Repository patterns with tenant-aware queries
- Use case pattern (CreateUserUseCase)

**When to Keep**:

- ✅ Your app needs user authentication
- ✅ You want to learn the patterns
- ✅ You're building a similar domain

**When to Remove**:

- ❌ Using external authentication (Auth0, Keycloak, etc.)
- ❌ Want a completely clean start
- ❌ Your domain is very different

### 2. Orders Module (`modules/orders/`)

**Purpose**: Demonstrates business domain modeling and inter-module communication

**What It Shows**:

- Order entity with multi-tenant isolation
- Money value object usage
- Event-driven communication (listening to UserCreatedEvent)
- Module boundaries and isolation
- Domain events (OrderCreatedEvent)

**When to Keep**:

- ✅ You want to see inter-module communication patterns
- ✅ You're learning event-driven architecture
- ✅ You need a reference implementation

**When to Remove**:

- ❌ You don't need order management
- ❌ Want a minimal starting point
- ❌ Your domain is completely different

## 🔄 How to Remove Example Modules

### Step 1: Delete Module Directories

```bash
# Remove example modules
rm -rf modules/identity
rm -rf modules/orders
```

### Step 2: Update `settings.gradle.kts`

```kotlin
rootProject.name = "your-app-name"

// Keep these
include("modules:shared")
include("app")

// Remove these lines
// include("modules:identity")
// include("modules:orders")
```

### Step 3: Update `app/build.gradle.kts`

```kotlin
dependencies {
    // Keep this
    implementation(project(":modules:shared"))
    
    // Remove these lines
    // implementation(project(":modules:identity"))
    // implementation(project(":modules:orders"))
    
    // ... rest of dependencies
}
```

### Step 4: Clean Up Database Migrations

Edit `app/src/main/resources/db/migration/V1__initial_schema.sql`:

```sql
-- Remove or comment out example tables:
-- DROP TABLE IF EXISTS users;
-- DROP TABLE IF EXISTS user_roles;
-- DROP TABLE IF EXISTS orders;

-- Add your own schema here
```

### Step 5: Clean Up GraphQL Schema

Edit `app/src/main/resources/graphql/schema.graphqls`:

```graphql
# Remove example types
# type User { ... }
# type Query { users: [User!]! }
# type Mutation { createUser(...): User! }

# Add your own schema here
type Query {
    # Your queries
}

type Mutation {
    # Your mutations
}
```

### Step 6: Remove Example Tests

```bash
# Remove example integration tests
rm -rf app/src/test/kotlin/com/example/integration/UserIntegrationTest.kt
```

### Step 7: Verify Build

```bash
./gradlew clean build
```

## ✨ Adding Your Own Modules

After removing examples, add your own business modules:

```bash
# Create your module
mkdir -p modules/your-module/src/main/kotlin/com/example/yourmodule/{domain,application,infrastructure,interfaces}

# Add to settings.gradle.kts
include("modules:your-module")

# Add to app/build.gradle.kts
implementation(project(":modules:your-module"))
```

Follow the hexagonal architecture pattern demonstrated in the example modules.

## 📚 What to Learn from Examples

Even if you remove the example modules, study them first to understand:

1. **Hexagonal Architecture**: How to organize domain, application, infrastructure, and interfaces
2. **Multi-Tenancy**: How to implement tenant isolation at entity and repository levels
3. **Event-Driven Communication**: How modules communicate via domain events
4. **Value Objects**: How to use type-safe value objects (Money, Email, etc.)
5. **Testing**: How to write integration tests with Testcontainers
6. **API Design**: How to implement both REST and GraphQL APIs

## 🎓 Recommended Approach

**For Learning:**

1. Keep example modules initially
2. Study the patterns and architecture
3. Build your first module alongside the examples
4. Remove examples once you're comfortable

**For Production:**

1. Clone the boilerplate
2. Remove example modules immediately
3. Keep only the framework (shared + app)
4. Build your domain modules from scratch

## 📖 Summary

| Component | Status | Purpose |
|-----------|--------|---------|
| `modules/shared/` | ✅ Required | Domain-agnostic framework components |
| `app/` | ✅ Required | Application entry point and configuration |
| `modules/identity/` | 📘 Example | Demonstrates auth/user management patterns |
| `modules/orders/` | 📘 Example | Demonstrates business domain patterns |
| Build files | ✅ Required | Project structure and dependencies |
| Docker files | ✅ Required | Deployment and infrastructure |
| Documentation | 📘 Reference | Guides and best practices |

**Remember**: The framework is designed to be minimal and domain-agnostic. Example modules are teaching tools, not requirements.
