# Module Boundary Enforcement

## Overview

Module boundary enforcement ensures that modules maintain clear separation of concerns and don't create unwanted dependencies. This document covers Spring Modulith and ArchUnit patterns for enforcing boundaries in both monolith and microservices modes.

## Spring Modulith

### What is Spring Modulith?

Spring Modulith is a Spring project that helps build modular monoliths by:

- Defining module boundaries
- Enforcing module isolation
- Managing inter-module communication
- Generating module documentation

### Module Structure

```
modules/
├── shared/                    # REQUIRED: Shared kernel
│   ├── domain/
│   │   ├── events/           # Domain event interfaces
│   │   └── types/            # Value objects
│   └── tenant/               # Tenant context
├── identity/                 # Identity module
│   ├── domain/               # Domain logic (private)
│   ├── application/          # Use cases (private)
│   ├── infrastructure/       # Persistence (private)
│   └── interfaces/           # REST/GraphQL (public)
└── orders/                   # Orders module
    ├── domain/
    ├── application/
    ├── infrastructure/
    └── interfaces/
```

### Module Naming Convention

Spring Modulith uses package structure to define modules:

```
com.example.project.{module}.{layer}

com.example.project.identity.domain
com.example.project.identity.application
com.example.project.identity.infrastructure
com.example.project.identity.interfaces

com.example.project.orders.domain
com.example.project.orders.application
com.example.project.orders.infrastructure
com.example.project.orders.interfaces
```

### Module API Definition

Define public API for each module:

```kotlin
// modules/identity/src/main/kotlin/com/example/project/identity/interfaces/UserApi.kt
package com.example.project.identity.interfaces

import org.springframework.modulith.NamedInterface

@NamedInterface("user-api")
interface UserApi {
    fun createUser(request: CreateUserRequest): UserResponse
    fun getUser(id: Long): UserResponse
    fun updateUser(id: Long, request: UpdateUserRequest): UserResponse
}

@NamedInterface("auth-api")
interface AuthApi {
    fun authenticate(credentials: AuthCredentials): AuthToken
    fun validateToken(token: String): Boolean
}
```

### Module Dependencies

Define allowed dependencies between modules:

```kotlin
// modules/orders/src/main/kotlin/com/example/project/orders/OrdersModule.kt
package com.example.project.orders

import org.springframework.modulith.Module
import org.springframework.modulith.ModuleProperties

@Module(
    displayName = "Orders Module",
    description = "Handles order management"
)
@ModuleProperties(
    allowedDependencies = [
        "identity",  // Can depend on identity module
        "shared"     // Can depend on shared module
    ]
)
class OrdersModule
```

### Example: Spring Modulith Configuration

```kotlin
// build.gradle.kts
dependencies {
    implementation("org.springframework.modulith:spring-modulith-starter-core:1.1.0")
    testImplementation("org.springframework.modulith:spring-modulith-starter-test:1.1.0")
}

// src/test/kotlin/com/example/project/ModularityTests.kt
@SpringBootTest
class ModularityTests {
    
    @Test
    fun verifyModuleStructure(modules: Modules) {
        // Verify module structure
        modules.verify(
            Architectures.onlyNamedInterfaces(),
            Architectures.noInternalDependencies()
        )
    }
    
    @Test
    fun verifyModuleDependencies(modules: Modules) {
        // Verify allowed dependencies
        modules.verify(
            Architectures.allowedDependencies()
                .from("orders").to("identity", "shared")
                .from("identity").to("shared")
                .from("shared").toNoOne()
        )
    }
}
```

## ArchUnit

### What is ArchUnit?

ArchUnit is a Java library for testing architecture rules:

- Enforce package structure
- Verify dependency rules
- Test layer isolation
- Validate naming conventions

### Basic Architecture Rules

```kotlin
// src/test/kotlin/com/example/project/ArchitectureTests.kt
class ArchitectureTests {
    
    private val classes = ClassFileImporter()
        .importPackages("com.example.project")
    
    @Test
    fun layersShouldNotDependOnEachOther() {
        // Domain should not depend on infrastructure
        noClasses()
            .that().resideInAPackage("..domain..")
            .should().dependOnClassesThat().resideInAPackage("..infrastructure..")
            .check(classes)
    }
    
    @Test
    fun interfacesShouldNotDependOnImplementations() {
        // Interfaces should not depend on implementations
        noClasses()
            .that().resideInAPackage("..interfaces..")
            .should().dependOnClassesThat().resideInAPackage("..infrastructure..")
            .check(classes)
    }
    
    @Test
    fun repositoriesShouldOnlyBeUsedByServices() {
        // Only services should use repositories
        classes()
            .that().resideInAPackage("..infrastructure..repository..")
            .should().onlyBeAccessedByClassesThat()
            .resideInAPackage("..application..")
            .check(classes)
    }
}
```

### Module Boundary Rules

```kotlin
class ModuleBoundaryTests {
    
    private val classes = ClassFileImporter()
        .importPackages("com.example.project")
    
    @Test
    fun identityModuleShouldNotDependOnOrdersModule() {
        // Identity module should not depend on orders
        noClasses()
            .that().resideInAPackage("com.example.project.identity..")
            .should().dependOnClassesThat().resideInAPackage("com.example.project.orders..")
            .check(classes)
    }
    
    @Test
    fun ordersModuleCanDependOnIdentityModule() {
        // Orders module can depend on identity
        classes()
            .that().resideInAPackage("com.example.project.orders..")
            .should().onlyDependOnClassesThat()
            .resideInAnyPackage(
                "com.example.project.orders..",
                "com.example.project.identity.interfaces..",
                "com.example.project.shared..",
                "java..",
                "kotlin..",
                "org.springframework.."
            )
            .check(classes)
    }
    
    @Test
    fun modulesCanOnlyAccessPublicInterfaces() {
        // Orders module can only access identity's public interfaces
        classes()
            .that().resideInAPackage("com.example.project.orders..")
            .should().onlyDependOnClassesThat()
            .resideInAnyPackage(
                "com.example.project.identity.interfaces..",  // Public API
                "com.example.project.shared.."
            )
            .check(classes)
    }
}
```

### Naming Convention Rules

```kotlin
class NamingConventionTests {
    
    private val classes = ClassFileImporter()
        .importPackages("com.example.project")
    
    @Test
    fun servicesShouldEndWithService() {
        classes()
            .that().resideInAPackage("..application..")
            .and().haveNameMatching(".*Service")
            .should().beInterfaces()
            .orShould().haveSimpleNameEndingWith("Service")
            .check(classes)
    }
    
    @Test
    fun repositoriesShouldEndWithRepository() {
        classes()
            .that().resideInAPackage("..infrastructure..repository..")
            .should().haveSimpleNameEndingWith("Repository")
            .check(classes)
    }
    
    @Test
    fun eventsShouldEndWithEvent() {
        classes()
            .that().resideInAPackage("..domain..event..")
            .should().haveSimpleNameEndingWith("Event")
            .check(classes)
    }
    
    @Test
    fun dtosShouldEndWithDto() {
        classes()
            .that().resideInAPackage("..interfaces..dto..")
            .should().haveSimpleNameEndingWith("Dto")
            .check(classes)
    }
}
```

### Dependency Rule Examples

```kotlin
class DependencyRuleTests {
    
    private val classes = ClassFileImporter()
        .importPackages("com.example.project")
    
    @Test
    fun controllersShouldNotAccessRepositories() {
        // Controllers should not directly access repositories
        noClasses()
            .that().resideInAPackage("..interfaces..controller..")
            .should().dependOnClassesThat().resideInAPackage("..infrastructure..repository..")
            .check(classes)
    }
    
    @Test
    fun domainShouldNotDependOnSpringFramework() {
        // Domain should not depend on Spring
        noClasses()
            .that().resideInAPackage("..domain..")
            .should().dependOnClassesThat().resideInAPackage("org.springframework..")
            .check(classes)
    }
    
    @Test
    fun infrastructureShouldNotDependOnInterfaces() {
        // Infrastructure should not depend on interfaces
        noClasses()
            .that().resideInAPackage("..infrastructure..")
            .should().dependOnClassesThat().resideInAPackage("..interfaces..")
            .check(classes)
    }
    
    @Test
    fun eventListenersShouldNotCallEachOther() {
        // Event listeners should not call each other
        noClasses()
            .that().resideInAPackage("..application..listener..")
            .should().dependOnClassesThat()
            .resideInAPackage("..application..listener..")
            .check(classes)
    }
}
```

## Enforcement in Both Modes

### Monolith Mode

In monolith mode, enforce boundaries at compile time:

```kotlin
// src/test/kotlin/com/example/project/MonolithModeBoundaryTests.kt
@SpringBootTest
class MonolithModeBoundaryTests {
    
    @Test
    fun verifyModuleBoundariesInMonolithMode(modules: Modules) {
        // Verify Spring Modulith boundaries
        modules.verify(
            Architectures.onlyNamedInterfaces(),
            Architectures.noInternalDependencies()
        )
    }
    
    @Test
    fun verifyArchitectureRulesInMonolithMode() {
        // Verify ArchUnit rules
        val classes = ClassFileImporter()
            .importPackages("com.example.project")
        
        noClasses()
            .that().resideInAPackage("..domain..")
            .should().dependOnClassesThat().resideInAPackage("..infrastructure..")
            .check(classes)
    }
}
```

### Microservices Mode

In microservices mode, enforce boundaries at service boundaries:

```kotlin
// src/test/kotlin/com/example/project/MicroservicesBoundaryTests.kt
class MicroservicesBoundaryTests {
    
    @Test
    fun verifyServiceContractsAreRespected() {
        // Verify service contracts (REST, Kafka, etc.)
        // Use contract testing (Pact, Spring Cloud Contract)
    }
    
    @Test
    fun verifyNoDirectDatabaseAccess() {
        // Services should not access other service databases
        // Verify through API contracts
    }
    
    @Test
    fun verifyAsyncCommunicationPatterns() {
        // Verify Kafka message contracts
        // Verify event schema compatibility
    }
}
```

## Best Practices

### 1. Define Clear Module Boundaries

```kotlin
// Good: Clear module structure
com.example.project.identity.domain
com.example.project.identity.application
com.example.project.identity.infrastructure
com.example.project.identity.interfaces

// Bad: Unclear boundaries
com.example.project.user
com.example.project.auth
com.example.project.profile
```

### 2. Use Named Interfaces for Public APIs

```kotlin
// Good: Clear public API
@NamedInterface("user-api")
interface UserApi {
    fun createUser(request: CreateUserRequest): UserResponse
}

// Bad: No clear public API
class UserService {
    fun createUser(request: CreateUserRequest): UserResponse
}
```

### 3. Enforce Boundaries with Tests

```kotlin
// Good: Enforce boundaries
@Test
fun verifyModuleBoundaries(modules: Modules) {
    modules.verify(Architectures.onlyNamedInterfaces())
}

// Bad: No enforcement
// Boundaries are just documentation
```

### 4. Document Module Dependencies

```kotlin
// Good: Document dependencies
@ModuleProperties(
    allowedDependencies = ["identity", "shared"]
)
class OrdersModule

// Bad: No documentation
class OrdersModule
```

### 5. Use Consistent Naming

```kotlin
// Good: Consistent naming
UserService, UserRepository, UserEvent, UserDto

// Bad: Inconsistent naming
UserManager, UserDAO, UserCreated, UserResponse
```

## Troubleshooting

### Issue: Circular Dependencies

```kotlin
// Problem: A depends on B, B depends on A
// Solution: Extract common code to shared module

// Before
com.example.project.identity.domain.User
com.example.project.orders.domain.Order (depends on User)
com.example.project.identity.domain (depends on Order)

// After
com.example.project.shared.domain.User
com.example.project.identity.domain (depends on shared)
com.example.project.orders.domain (depends on shared)
```

### Issue: Boundary Violations

```kotlin
// Problem: Module accessing internal classes
// Solution: Use public interfaces

// Before
val service = OrdersService()  // Internal class

// After
val service = ordersApi.getService()  // Public interface
```

### Issue: Test Failures

```kotlin
// Problem: Architecture tests failing
// Solution: Fix violations or update rules

// Before
noClasses()
    .that().resideInAPackage("..domain..")
    .should().dependOnClassesThat().resideInAPackage("..infrastructure..")
    .check(classes)  // Fails

// After
// Fix: Move infrastructure dependency to application layer
// Or: Update rule if violation is intentional
```

## Key Takeaways

1. **Use Spring Modulith** - Define module boundaries
2. **Use ArchUnit** - Enforce architecture rules
3. **Define public APIs** - Use named interfaces
4. **Test boundaries** - Verify in both modes
5. **Document dependencies** - Make relationships explicit
6. **Consistent naming** - Follow conventions
7. **Gradual enforcement** - Start with critical rules

## Related Documentation

- [When to Use Each Mode](when-to-use-each-mode.md)
- [Communication Patterns](communication-patterns-both-modes.md)
- [Monolith Mode Testing](monolith-mode-testing.md)
- [Microservices Mode Testing](microservices-mode-testing.md)
