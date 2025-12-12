# Customization Guide

This boilerplate includes example modules (`identity` and `orders`) to demonstrate architecture patterns. This guide explains how to customize it for your project.

## Understanding the Structure

### Required Components (Keep These)

**`modules/shared/`** - Core framework

- `TenantContext` - Multi-tenant context management
- `DomainEvent` - Base event interface
- Value objects (`EmailAddress`, `PhoneNumber`, `Money`)
- Common types and utilities

**`app/`** - Application entry point

- `Application.kt` - Main Spring Boot application
- Configuration classes (multi-tenancy, web, security)
- Application properties
- Database migrations
- Tests

### Example Components (Optional)

**`modules/identity/`** - Example authentication module

- User entity with multi-tenant support
- Argon2id password hashing
- JWT-ready authentication
- MFA support structure
- REST and GraphQL APIs

**`modules/orders/`** - Example business domain module

- Order entity with Money value object
- Event-driven communication
- Inter-module event handlers
- Demonstrates module boundaries

## Customization Scenarios

### Scenario 1: "I want a clean slate"

**Best for:** Starting a completely new project with your own domains

**Steps:**

1. **Remove example modules:**

```bash
# Windows
rmdir /s /q modules\identity
rmdir /s /q modules\orders

# Linux/Mac
rm -rf modules/identity modules/orders
```

2. **Update `settings.gradle.kts`:**

```kotlin
rootProject.name = "my-app"

include("modules:shared")
include("app")
// Removed: include("modules:identity")
// Removed: include("modules:orders")
```

3. **Update `app/build.gradle.kts`:**

```kotlin
dependencies {
    // Modules
    implementation(project(":modules:shared"))
    // Removed: implementation(project(":modules:identity"))
    // Removed: implementation(project(":modules:orders"))
    
    // Keep all other dependencies...
}
```

4. **Clean database migrations:**

Edit `app/src/main/resources/db/migration/V1__initial_schema.sql`:

```sql
-- Remove users, user_roles, and orders tables
-- Add your own tables here
```

5. **Clean GraphQL schema:**

Edit `app/src/main/resources/graphql/schema.graphqls`:

```graphql
# Remove User types
# Add your own types
type Query {
    # Your queries
}

type Mutation {
    # Your mutations
}
```

6. **Remove example tests:**

```bash
# Windows
del app\src\test\kotlin\com\example\integration\UserIntegrationTest.kt

# Linux/Mac
rm app/src/test/kotlin/com/example/integration/UserIntegrationTest.kt
```

7. **Start adding your modules** (see "Adding Your First Module" below)

### Scenario 2: "I need authentication, but not orders"

**Best for:** Apps that need user management but different business domains

**Steps:**

1. **Keep identity, remove orders:**

```bash
# Windows
rmdir /s /q modules\orders

# Linux/Mac
rm -rf modules/orders
```

2. **Update `settings.gradle.kts`:**

```kotlin
include("modules:shared")
include("modules:identity")
include("app")
// Removed: include("modules:orders")
```

3. **Update `app/build.gradle.kts`:**

```kotlin
dependencies {
    implementation(project(":modules:shared"))
    implementation(project(":modules:identity"))
    // Removed: implementation(project(":modules:orders"))
    // ...
}
```

4. **Clean database migrations:**

Edit `app/src/main/resources/db/migration/V1__initial_schema.sql`:

```sql
-- Keep users and user_roles tables
-- Remove orders table
```

5. **Update GraphQL schema:**

```graphql
# Keep User types
# Remove Order types (if any)
```

6. **Add your business modules** alongside identity

### Scenario 3: "I want to learn from examples first"

**Best for:** Learning the patterns before building your own

**Steps:**

1. **Keep everything as-is**
2. **Run the application:**

```bash
docker-compose up -d
./gradlew :app:bootRun
```

3. **Explore the examples:**
   - Study `modules/identity/` for authentication patterns
   - Study `modules/orders/` for business domain patterns
   - Look at event communication between modules
   - Review tests to understand testing strategies

4. **Add your modules alongside:**

```bash
mkdir -p modules/your-module/src/main/kotlin/com/example/yourmodule
```

5. **Reference example patterns when building**

6. **Remove examples later when comfortable**

## Adding Your First Module

Let's say you're building a **Product Catalog** module:

### Step 1: Create Module Structure

```bash
mkdir -p modules/catalog/src/main/kotlin/com/example/catalog/domain
mkdir -p modules/catalog/src/main/kotlin/com/example/catalog/application
mkdir -p modules/catalog/src/main/kotlin/com/example/catalog/infrastructure
mkdir -p modules/catalog/src/main/kotlin/com/example/catalog/interfaces/rest
mkdir -p modules/catalog/src/main/kotlin/com/example/catalog/interfaces/graphql
mkdir -p modules/catalog/src/test/kotlin/com/example/catalog
```

### Step 2: Create `modules/catalog/build.gradle.kts`

```kotlin
plugins {
    kotlin("jvm")
    kotlin("plugin.spring")
    kotlin("plugin.jpa")
}

dependencies {
    implementation(project(":modules:shared"))
    
    // Spring Boot
    implementation("org.springframework.boot:spring-boot-starter-web")
    implementation("org.springframework.boot:spring-boot-starter-data-jpa")
    implementation("org.springframework.boot:spring-boot-starter-validation")
    implementation("org.springframework.boot:spring-boot-starter-graphql")
}
```

### Step 3: Add to `settings.gradle.kts`

```kotlin
include("modules:catalog")
```

### Step 4: Add to `app/build.gradle.kts`

```kotlin
dependencies {
    implementation(project(":modules:catalog"))
    // ...
}
```

### Step 5: Create Domain Entity

`modules/catalog/src/main/kotlin/com/example/catalog/domain/Product.kt`:

```kotlin
package com.example.catalog.domain

import com.example.shared.types.Money
import jakarta.persistence.*
import java.time.Instant
import java.util.UUID

@Entity
@Table(
    name = "products",
    indexes = [
        Index(name = "idx_product_tenant", columnList = "tenant_id")
    ]
)
class Product(
    @Id
    val id: String = UUID.randomUUID().toString(),

    @Column(nullable = false)
    var name: String,

    @Column(nullable = false)
    var description: String,

    @Column(nullable = false)
    var priceCents: Long,

    @Column(nullable = false, length = 3)
    var currency: String = "USD",

    @Column(nullable = false)
    val tenantId: String,

    @Column(nullable = false)
    val createdAt: Instant = Instant.now(),

    @Column(nullable = false)
    var updatedAt: Instant = Instant.now()
) {
    fun getPrice(): Money = Money(priceCents, currency)

    fun setPrice(money: Money) {
        priceCents = money.amount
        currency = money.currency
        updatedAt = Instant.now()
    }
}
```

### Step 6: Create Domain Event

`modules/catalog/src/main/kotlin/com/example/catalog/domain/ProductCreatedEvent.kt`:

```kotlin
package com.example.catalog.domain

import com.example.shared.events.BaseDomainEvent

data class ProductCreatedEvent(
    override val aggregateId: String,
    override val tenantId: String,
    val name: String,
    val priceCents: Long
) : BaseDomainEvent(tenantId = tenantId) {
    override val eventType: String = "ProductCreated"
    override val aggregateType: String = "Product"
}
```

### Step 7: Create Repository

`modules/catalog/src/main/kotlin/com/example/catalog/infrastructure/ProductRepository.kt`:

```kotlin
package com.example.catalog.infrastructure

import com.example.catalog.domain.Product
import org.springframework.data.jpa.repository.JpaRepository
import org.springframework.stereotype.Repository

@Repository
interface ProductRepository : JpaRepository<Product, String> {
    fun findAllByTenantId(tenantId: String): List<Product>
}
```

### Step 8: Create Use Case

`modules/catalog/src/main/kotlin/com/example/catalog/application/CreateProductUseCase.kt`:

```kotlin
package com.example.catalog.application

import com.example.catalog.domain.Product
import com.example.catalog.domain.ProductCreatedEvent
import com.example.catalog.infrastructure.ProductRepository
import com.example.shared.tenant.TenantContext
import org.springframework.context.ApplicationEventPublisher
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional

@Service
class CreateProductUseCase(
    private val productRepository: ProductRepository,
    private val eventPublisher: ApplicationEventPublisher
) {
    @Transactional
    fun execute(command: CreateProductCommand): Product {
        val tenantId = TenantContext.getTenantId()
            ?: throw IllegalStateException("Tenant context not set")

        val product = Product(
            name = command.name,
            description = command.description,
            priceCents = command.priceCents,
            currency = command.currency,
            tenantId = tenantId
        )

        val savedProduct = productRepository.save(product)

        val event = ProductCreatedEvent(
            aggregateId = savedProduct.id,
            tenantId = tenantId,
            name = savedProduct.name,
            priceCents = savedProduct.priceCents
        )
        eventPublisher.publishEvent(event)

        return savedProduct
    }
}

data class CreateProductCommand(
    val name: String,
    val description: String,
    val priceCents: Long,
    val currency: String = "USD"
)
```

### Step 9: Create REST Controller

`modules/catalog/src/main/kotlin/com/example/catalog/interfaces/rest/ProductController.kt`:

```kotlin
package com.example.catalog.interfaces.rest

import com.example.catalog.application.CreateProductCommand
import com.example.catalog.application.CreateProductUseCase
import com.example.catalog.infrastructure.ProductRepository
import com.example.shared.tenant.TenantContext
import io.swagger.v3.oas.annotations.Operation
import io.swagger.v3.oas.annotations.tags.Tag
import org.springframework.http.HttpStatus
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.*

@RestController
@RequestMapping("/api/v1/products")
@Tag(name = "Products", description = "Product catalog endpoints")
class ProductController(
    private val createProductUseCase: CreateProductUseCase,
    private val productRepository: ProductRepository
) {

    @PostMapping
    @Operation(summary = "Create a new product")
    fun createProduct(@RequestBody request: CreateProductRequest): ResponseEntity<ProductResponse> {
        val command = CreateProductCommand(
            name = request.name,
            description = request.description,
            priceCents = request.priceCents,
            currency = request.currency
        )
        val product = createProductUseCase.execute(command)
        return ResponseEntity.status(HttpStatus.CREATED).body(product.toResponse())
    }

    @GetMapping
    @Operation(summary = "List all products for current tenant")
    fun listProducts(): ResponseEntity<List<ProductResponse>> {
        val tenantId = TenantContext.getTenantId()
            ?: throw IllegalStateException("Tenant context not set")
        
        val products = productRepository.findAllByTenantId(tenantId)
        return ResponseEntity.ok(products.map { it.toResponse() })
    }
}

data class CreateProductRequest(
    val name: String,
    val description: String,
    val priceCents: Long,
    val currency: String = "USD"
)

data class ProductResponse(
    val id: String,
    val name: String,
    val description: String,
    val priceCents: Long,
    val currency: String
)

private fun com.example.catalog.domain.Product.toResponse() = ProductResponse(
    id = id,
    name = name,
    description = description,
    priceCents = priceCents,
    currency = currency
)
```

### Step 10: Create Migration

`app/src/main/resources/db/migration/V2__add_products.sql`:

```sql
CREATE TABLE IF NOT EXISTS products (
    id VARCHAR(255) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT NOT NULL,
    price_cents BIGINT NOT NULL,
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',
    tenant_id VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_product_tenant ON products(tenant_id);
```

### Step 11: Test Your Module

```bash
./gradlew :modules:catalog:test
./gradlew :app:bootRun
```

Test the API:

```bash
curl -X POST http://localhost:8080/api/v1/products \
  -H "Content-Type: application/json" \
  -H "X-Tenant-ID: tenant-1" \
  -d '{
    "name": "Laptop",
    "description": "High-performance laptop",
    "priceCents": 99999,
    "currency": "USD"
  }'
```

## Common Customizations

### Change Package Name

Replace `com.example` with your package:

1. Rename directories
2. Update package declarations in all `.kt` files
3. Update `Application.kt` `@SpringBootApplication` scan path
4. Update `@Modulith` configuration

### Change Database

Replace PostgreSQL with MySQL/MariaDB:

1. Update `app/build.gradle.kts`:

```kotlin
implementation("com.mysql:mysql-connector-j")
```

2. Update `application.yml`:

```yaml
spring:
  datasource:
    url: jdbc:mysql://localhost:3306/enterprise_db
    driver-class-name: com.mysql.cj.jdbc.Driver
  jpa:
    properties:
      hibernate:
        dialect: org.hibernate.dialect.MySQLDialect
```

### Disable Multi-Tenancy

If you don't need multi-tenancy:

1. Remove `TenantInterceptor` and `MultiTenantDataSourceConfig`
2. Remove `tenantId` fields from entities
3. Remove tenant-aware repository methods
4. Simplify to single-schema database

### Disable GraphQL

If you only need REST:

1. Remove GraphQL dependencies from `app/build.gradle.kts`
2. Delete `graphql/` directory
3. Delete GraphQL controllers

### Add GraphQL Support to Your Module

If you want GraphQL in addition to REST:

1. Create GraphQL controller:

`modules/catalog/src/main/kotlin/com/example/catalog/interfaces/graphql/ProductGraphQLController.kt`:

```kotlin
package com.example.catalog.interfaces.graphql

import com.example.catalog.application.CreateProductCommand
import com.example.catalog.application.CreateProductUseCase
import com.example.catalog.infrastructure.ProductRepository
import com.example.shared.tenant.TenantContext
import org.springframework.graphql.data.method.annotation.Argument
import org.springframework.graphql.data.method.annotation.MutationMapping
import org.springframework.graphql.data.method.annotation.QueryMapping
import org.springframework.stereotype.Controller

@Controller
class ProductGraphQLController(
    private val createProductUseCase: CreateProductUseCase,
    private val productRepository: ProductRepository
) {

    @QueryMapping
    fun products(): List<ProductGraphQLResponse> {
        val tenantId = TenantContext.getTenantId()
            ?: throw IllegalStateException("Tenant context not set")
        
        return productRepository.findAllByTenantId(tenantId)
            .map { it.toGraphQLResponse() }
    }

    @MutationMapping
    fun createProduct(@Argument input: CreateProductInput): ProductGraphQLResponse {
        val command = CreateProductCommand(
            name = input.name,
            description = input.description,
            priceCents = input.priceCents,
            currency = input.currency
        )
        val product = createProductUseCase.execute(command)
        return product.toGraphQLResponse()
    }
}

data class CreateProductInput(
    val name: String,
    val description: String,
    val priceCents: Long,
    val currency: String = "USD"
)

data class ProductGraphQLResponse(
    val id: String,
    val name: String,
    val description: String,
    val priceCents: Long,
    val currency: String
)

private fun com.example.catalog.domain.Product.toGraphQLResponse() = ProductGraphQLResponse(
    id = id,
    name = name,
    description = description,
    priceCents = priceCents,
    currency = currency
)
```

2. Update GraphQL schema in `app/src/main/resources/graphql/schema.graphqls`:

```graphql
type Query {
    products: [Product!]!
}

type Mutation {
    createProduct(input: CreateProductInput!): Product!
}

type Product {
    id: ID!
    name: String!
    description: String!
    priceCents: Long!
    currency: String!
}

input CreateProductInput {
    name: String!
    description: String!
    priceCents: Long!
    currency: String = "USD"
}
```

### Add Event Handlers for Inter-Module Communication

Listen to events from other modules:

`modules/catalog/src/main/kotlin/com/example/catalog/application/UserCreatedEventHandler.kt`:

```kotlin
package com.example.catalog.application

import org.slf4j.LoggerFactory
import org.springframework.context.event.EventListener
import org.springframework.stereotype.Component

@Component
class UserCreatedEventHandler {
    private val logger = LoggerFactory.getLogger(javaClass)

    @EventListener
    fun handleUserCreated(event: Any) {
        // React to user creation
        // e.g., create default product recommendations
        logger.info("Catalog module received user created event: $event")
    }
}
```

### Configure Module-Specific Properties

Add module-specific configuration:

`modules/catalog/src/main/kotlin/com/example/catalog/CatalogProperties.kt`:

```kotlin
package com.example.catalog

import org.springframework.boot.context.properties.ConfigurationProperties
import org.springframework.stereotype.Component

@Component
@ConfigurationProperties(prefix = "catalog")
data class CatalogProperties(
    var maxProductsPerTenant: Int = 10000,
    var enableRecommendations: Boolean = true,
    var cacheEnabled: Boolean = true
)
```

In `application.yml`:

```yaml
catalog:
  max-products-per-tenant: 10000
  enable-recommendations: true
  cache-enabled: true
```

## Best Practices

### Module Independence

- Each module should be independently deployable
- Avoid direct dependencies between business modules
- Use events for inter-module communication
- Keep shared module minimal and domain-agnostic

### Testing Strategy

- **Unit tests**: Test domain logic in isolation
- **Component tests**: Test module with in-memory database (monolith mode)
- **Integration tests**: Test inter-module communication (microservices mode)
- **E2E tests**: Test complete user flows

Example test:

```kotlin
@SpringBootTest
@Testcontainers
class CatalogIntegrationTest {

    @Autowired
    private lateinit var mockMvc: MockMvc

    companion object {
        @Container
        val postgres = PostgreSQLContainer<Nothing>("postgres:16-alpine")

        @JvmStatic
        @DynamicPropertySource
        fun properties(registry: DynamicPropertyRegistry) {
            registry.add("spring.datasource.url", postgres::getJdbcUrl)
            registry.add("spring.datasource.username", postgres::getUsername)
            registry.add("spring.datasource.password", postgres::getPassword)
        }
    }

    @Test
    fun `should create product`() {
        mockMvc.perform(
            post("/api/v1/products")
                .header("X-Tenant-ID", "test-tenant")
                .contentType(MediaType.APPLICATION_JSON)
                .content("""{"name":"Laptop","description":"Fast","priceCents":99999}""")
        )
            .andExpect(status().isCreated)
            .andExpect(jsonPath("$.name").value("Laptop"))
    }
}
```

### Security Considerations

- Always validate tenant context in controllers
- Use `@PreAuthorize` for role-based access control
- Validate input at controller layer
- Sanitize user input to prevent injection attacks

Example:

```kotlin
@PreAuthorize("hasRole('ADMIN')")
@DeleteMapping("/{id}")
fun deleteProduct(@PathVariable id: String): ResponseEntity<Void> {
    val tenantId = TenantContext.getTenantId()
        ?: throw IllegalStateException("Tenant context not set")
    
    val product = productRepository.findById(id)
        .orElseThrow { NoSuchElementException("Product not found") }
    
    // Verify tenant access
    if (product.tenantId != tenantId) {
        throw IllegalAccessException("Access denied")
    }
    
    productRepository.delete(product)
    return ResponseEntity.noContent().build()
}
```

### Performance Optimization

- Use caching for frequently accessed data
- Implement pagination for list endpoints
- Use database indexes on tenant_id and frequently queried fields
- Consider read replicas for read-heavy workloads

Example pagination:

```kotlin
@GetMapping
fun listProducts(
    @RequestParam(defaultValue = "0") page: Int,
    @RequestParam(defaultValue = "20") size: Int
): ResponseEntity<Page<ProductResponse>> {
    val tenantId = TenantContext.getTenantId()
        ?: throw IllegalStateException("Tenant context not set")
    
    val pageable = PageRequest.of(page, size)
    val products = productRepository.findAllByTenantId(tenantId, pageable)
    
    return ResponseEntity.ok(products.map { it.toResponse() })
}
```

## Troubleshooting

### Module Not Found

**Error**: `Project ':modules:your-module' not found`

**Solution**: Ensure module is added to `settings.gradle.kts`

### Circular Dependencies

**Error**: Circular dependency between modules

**Solution**:

- Remove direct module dependencies
- Use events for communication
- Move shared code to `modules/shared/`

### Tenant Context Not Set

**Error**: `Tenant context not set`

**Solution**:

- Ensure `X-Tenant-ID` header is sent
- Check `TenantInterceptor` is registered
- Verify interceptor path patterns

### Database Schema Not Found

**Error**: Schema "tenant_xyz" does not exist

**Solution**:

- Create schema manually: `CREATE SCHEMA tenant_xyz;`
- Run migrations for the schema
- Ensure tenant is properly registered

## Summary

- **`modules/shared/`** and **`app/`** are required
- **`modules/identity/`** and **`modules/orders/`** are examples
- Remove examples if you don't need them
- Keep examples to learn patterns
- Follow the same structure for your own modules
- Use the shared kernel for common functionality
- Test thoroughly in both monolith and microservices modes
- Always validate tenant context for security

Choose the scenario that fits your needs and start building!
