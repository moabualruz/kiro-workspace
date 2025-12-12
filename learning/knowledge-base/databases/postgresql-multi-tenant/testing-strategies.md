# Testing Strategies for Multi-Tenant Applications

## Overview

Testing multi-tenant applications requires special attention to tenant isolation, data integrity, and performance under multi-tenant load. This guide covers testing strategies using Testcontainers, JUnit, and Spring Boot Test.

## Testcontainers Setup

### Dependencies

```kotlin
// build.gradle.kts
dependencies {
    testImplementation("org.springframework.boot:spring-boot-starter-test")
    testImplementation("org.testcontainers:testcontainers:1.19.0")
    testImplementation("org.testcontainers:postgresql:1.19.0")
    testImplementation("org.testcontainers:junit-jupiter:1.19.0")
}
```

### Base Test Configuration

```kotlin
// BaseIntegrationTest.kt
@SpringBootTest
@Testcontainers
@ActiveProfiles("test")
abstract class BaseIntegrationTest {
    
    companion object {
        @Container
        @JvmStatic
        val postgres = PostgreSQLContainer<Nothing>("postgres:16").apply {
            withDatabaseName("test_db")
            withUsername("test")
            withPassword("test")
            withReuse(true) // Reuse container across tests
        }
        
        @DynamicPropertySource
        @JvmStatic
        fun configureProperties(registry: DynamicPropertyRegistry) {
            registry.add("spring.datasource.url", postgres::getJdbcUrl)
            registry.add("spring.datasource.username", postgres::getUsername)
            registry.add("spring.datasource.password", postgres::getPassword)
        }
    }
}
```

## Testing Schema-Per-Tenant

### Test Tenant Provisioning

```kotlin
@SpringBootTest
class TenantProvisioningTest : BaseIntegrationTest() {
    
    @Autowired
    private lateinit var tenantProvisioningService: TenantProvisioningService
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Test
    fun `should provision tenant schema successfully`() {
        // Given
        val tenantId = UUID.randomUUID()
        
        // When
        tenantProvisioningService.provisionTenant(tenantId)
        
        // Then
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        val schemaExists = jdbcTemplate.queryForObject(
            "SELECT EXISTS(SELECT 1 FROM information_schema.schemata WHERE schema_name = ?)",
            Boolean::class.java,
            schemaName
        )
        
        assertThat(schemaExists).isTrue()
        
        // Verify tables exist
        val tableCount = jdbcTemplate.queryForObject(
            "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = ?",
            Int::class.java,
            schemaName
        )
        
        assertThat(tableCount).isGreaterThan(0)
    }
    
    @Test
    fun `should apply migrations to tenant schema`() {
        // Given
        val tenantId = UUID.randomUUID()
        tenantProvisioningService.provisionTenant(tenantId)
        
        // When
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        // Then - Verify specific tables exist
        val tables = listOf("users", "orders", "products")
        tables.forEach { table ->
            val exists = jdbcTemplate.queryForObject(
                """
                SELECT EXISTS(
                    SELECT 1 FROM information_schema.tables 
                    WHERE table_schema = ? AND table_name = ?
                )
                """,
                Boolean::class.java,
                schemaName,
                table
            )
            assertThat(exists).isTrue()
        }
    }
}
```

### Test Tenant Isolation

```kotlin
@SpringBootTest
class TenantIsolationTest : BaseIntegrationTest() {
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @Autowired
    private lateinit var tenantProvisioningService: TenantProvisioningService
    
    @Test
    fun `should isolate data between tenants`() {
        // Given - Create two tenants
        val tenant1 = UUID.randomUUID()
        val tenant2 = UUID.randomUUID()
        
        tenantProvisioningService.provisionTenant(tenant1)
        tenantProvisioningService.provisionTenant(tenant2)
        
        // When - Create user in tenant1
        TenantContext.setTenantId(tenant1)
        val user1 = User(
            email = "user1@tenant1.com",
            name = "User 1"
        )
        userRepository.save(user1)
        
        // Create user in tenant2
        TenantContext.setTenantId(tenant2)
        val user2 = User(
            email = "user2@tenant2.com",
            name = "User 2"
        )
        userRepository.save(user2)
        
        // Then - Verify isolation
        TenantContext.setTenantId(tenant1)
        val tenant1Users = userRepository.findAll()
        assertThat(tenant1Users).hasSize(1)
        assertThat(tenant1Users[0].email).isEqualTo("user1@tenant1.com")
        
        TenantContext.setTenantId(tenant2)
        val tenant2Users = userRepository.findAll()
        assertThat(tenant2Users).hasSize(1)
        assertThat(tenant2Users[0].email).isEqualTo("user2@tenant2.com")
        
        // Cleanup
        TenantContext.clear()
    }
    
    @Test
    fun `should not allow cross-tenant data access`() {
        // Given
        val tenant1 = UUID.randomUUID()
        val tenant2 = UUID.randomUUID()
        
        tenantProvisioningService.provisionTenant(tenant1)
        tenantProvisioningService.provisionTenant(tenant2)
        
        // Create user in tenant1
        TenantContext.setTenantId(tenant1)
        val user = userRepository.save(User(
            email = "user@tenant1.com",
            name = "User"
        ))
        
        // When - Try to access from tenant2
        TenantContext.setTenantId(tenant2)
        val found = userRepository.findById(user.id)
        
        // Then - Should not find user from different tenant
        assertThat(found).isEmpty()
        
        TenantContext.clear()
    }
}
```

## Testing RLS

### Test RLS Policies

```kotlin
@SpringBootTest
class RlsPolicyTest : BaseIntegrationTest() {
    
    @Autowired
    private lateinit var entityManager: EntityManager
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @BeforeEach
    fun setupRls() {
        // Enable RLS on users table
        entityManager.createNativeQuery("""
            ALTER TABLE users ENABLE ROW LEVEL SECURITY;
            
            DROP POLICY IF EXISTS tenant_isolation_policy ON users;
            
            CREATE POLICY tenant_isolation_policy ON users
                USING (tenant_id = current_setting('app.current_tenant')::uuid);
        """).executeUpdate()
    }
    
    @Test
    fun `should enforce RLS policy`() {
        // Given - Create users for two tenants
        val tenant1 = UUID.randomUUID()
        val tenant2 = UUID.randomUUID()
        
        // Insert directly (bypassing RLS for setup)
        entityManager.createNativeQuery("""
            INSERT INTO users (id, tenant_id, email, name)
            VALUES 
                (:id1, :tenant1, 'user1@tenant1.com', 'User 1'),
                (:id2, :tenant2, 'user2@tenant2.com', 'User 2')
        """)
            .setParameter("id1", UUID.randomUUID())
            .setParameter("tenant1", tenant1)
            .setParameter("id2", UUID.randomUUID())
            .setParameter("tenant2", tenant2)
            .executeUpdate()
        
        // When - Set tenant context to tenant1
        entityManager.createNativeQuery("SET app.current_tenant = :tenantId")
            .setParameter("tenantId", tenant1.toString())
            .executeUpdate()
        
        // Then - Should only see tenant1 users
        val users = userRepository.findAll()
        assertThat(users).hasSize(1)
        assertThat(users[0].email).isEqualTo("user1@tenant1.com")
    }
    
    @Test
    fun `should prevent cross-tenant updates`() {
        // Given
        val tenant1 = UUID.randomUUID()
        val tenant2 = UUID.randomUUID()
        
        val userId = UUID.randomUUID()
        
        // Create user in tenant1
        entityManager.createNativeQuery("""
            INSERT INTO users (id, tenant_id, email, name)
            VALUES (:id, :tenant1, 'user@tenant1.com', 'User')
        """)
            .setParameter("id", userId)
            .setParameter("tenant1", tenant1)
            .executeUpdate()
        
        // When - Try to update from tenant2
        entityManager.createNativeQuery("SET app.current_tenant = :tenantId")
            .setParameter("tenantId", tenant2.toString())
            .executeUpdate()
        
        val updated = entityManager.createNativeQuery("""
            UPDATE users SET name = 'Hacker' WHERE id = :id
        """)
            .setParameter("id", userId)
            .executeUpdate()
        
        // Then - Update should affect 0 rows
        assertThat(updated).isEqualTo(0)
    }
}
```

## Performance Testing

### Load Testing with Multiple Tenants

```kotlin
@SpringBootTest
class MultiTenantLoadTest : BaseIntegrationTest() {
    
    @Autowired
    private lateinit var userService: UserService
    
    @Autowired
    private lateinit var tenantProvisioningService: TenantProvisioningService
    
    @Test
    fun `should handle concurrent requests from multiple tenants`() {
        // Given - Create 10 tenants
        val tenants = (1..10).map { UUID.randomUUID() }
        tenants.forEach { tenantProvisioningService.provisionTenant(it) }
        
        // When - Simulate concurrent requests
        val executor = Executors.newFixedThreadPool(20)
        val futures = tenants.flatMap { tenantId ->
            (1..10).map {
                CompletableFuture.supplyAsync({
                    TenantContext.setTenantId(tenantId)
                    try {
                        userService.createUser(
                            email = "user${it}@tenant.com",
                            name = "User $it"
                        )
                    } finally {
                        TenantContext.clear()
                    }
                }, executor)
            }
        }
        
        // Wait for all to complete
        CompletableFuture.allOf(*futures.toTypedArray()).get(30, TimeUnit.SECONDS)
        
        // Then - Verify all users created
        tenants.forEach { tenantId ->
            TenantContext.setTenantId(tenantId)
            val users = userService.getAllUsers()
            assertThat(users).hasSize(10)
            TenantContext.clear()
        }
        
        executor.shutdown()
    }
}
```

### Query Performance Testing

```kotlin
@SpringBootTest
class QueryPerformanceTest : BaseIntegrationTest() {
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @Test
    fun `should query efficiently with tenant_id index`() {
        // Given - Create large dataset
        val tenantId = UUID.randomUUID()
        TenantContext.setTenantId(tenantId)
        
        // Insert 10,000 users
        (1..10000).forEach { i ->
            userRepository.save(User(
                email = "user${i}@test.com",
                name = "User $i"
            ))
        }
        
        // When - Query with EXPLAIN ANALYZE
        val plan = jdbcTemplate.queryForList("""
            EXPLAIN ANALYZE
            SELECT * FROM users 
            WHERE tenant_id = ? AND email = 'user5000@test.com'
        """, tenantId)
        
        // Then - Verify index is used
        val planText = plan.joinToString("\n") { it.values.first().toString() }
        assertThat(planText).contains("Index Scan")
        assertThat(planText).doesNotContain("Seq Scan")
        
        TenantContext.clear()
    }
}
```

## Integration Testing

### Test Complete User Flow

```kotlin
@SpringBootTest
@AutoConfigureMockMvc
class UserFlowIntegrationTest : BaseIntegrationTest() {
    
    @Autowired
    private lateinit var mockMvc: MockMvc
    
    @Autowired
    private lateinit var tenantProvisioningService: TenantProvisioningService
    
    @Test
    fun `should complete user registration and login flow`() {
        // Given - Provision tenant
        val tenantId = UUID.randomUUID()
        tenantProvisioningService.provisionTenant(tenantId)
        
        // When - Register user
        val registerResponse = mockMvc.perform(
            post("/api/auth/register")
                .header("X-Tenant-ID", tenantId.toString())
                .contentType(MediaType.APPLICATION_JSON)
                .content("""
                    {
                        "email": "user@test.com",
                        "password": "password123",
                        "name": "Test User"
                    }
                """.trimIndent())
        )
            .andExpect(status().isCreated)
            .andReturn()
        
        // Then - Login with credentials
        mockMvc.perform(
            post("/api/auth/login")
                .header("X-Tenant-ID", tenantId.toString())
                .contentType(MediaType.APPLICATION_JSON)
                .content("""
                    {
                        "email": "user@test.com",
                        "password": "password123"
                    }
                """.trimIndent())
        )
            .andExpect(status().isOk)
            .andExpect(jsonPath("$.token").exists())
    }
}
```

## Test Data Management

### Test Data Builder

```kotlin
class TestDataBuilder(
    private val tenantId: UUID,
    private val userRepository: UserRepository,
    private val orderRepository: OrderRepository
) {
    
    fun createUser(
        email: String = "user@test.com",
        name: String = "Test User"
    ): User {
        TenantContext.setTenantId(tenantId)
        return userRepository.save(User(
            email = email,
            name = name
        )).also {
            TenantContext.clear()
        }
    }
    
    fun createOrder(
        user: User,
        totalAmount: BigDecimal = BigDecimal("100.00")
    ): Order {
        TenantContext.setTenantId(tenantId)
        return orderRepository.save(Order(
            userId = user.id,
            totalAmount = totalAmount,
            status = "pending"
        )).also {
            TenantContext.clear()
        }
    }
}
```

### Cleanup Between Tests

```kotlin
@SpringBootTest
class CleanupTest : BaseIntegrationTest() {
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @AfterEach
    fun cleanup() {
        // Clean up all tenant schemas
        val schemas = jdbcTemplate.queryForList(
            "SELECT schema_name FROM information_schema.schemata WHERE schema_name LIKE 'tenant_%'",
            String::class.java
        )
        
        schemas.forEach { schema ->
            jdbcTemplate.execute("DROP SCHEMA IF EXISTS $schema CASCADE")
        }
    }
}
```

## Best Practices

1. **Use Testcontainers**: Provides real PostgreSQL instance for accurate testing
2. **Test Isolation**: Verify tenants cannot access each other's data
3. **Test RLS Policies**: Ensure RLS policies work correctly
4. **Performance Testing**: Test with realistic data volumes
5. **Cleanup**: Clean up test data between tests
6. **Parallel Testing**: Use separate schemas for parallel test execution
7. **Test Migrations**: Verify Flyway migrations work correctly
8. **Integration Tests**: Test complete user flows
9. **Mock External Services**: Use WireMock for external API calls
10. **Test Error Scenarios**: Test failure cases and error handling

## References

- [Testcontainers Documentation](https://www.testcontainers.org/)
- [Spring Boot Testing](https://docs.spring.io/spring-boot/docs/current/reference/html/features.html#features.testing)
- [JUnit 5 Documentation](https://junit.org/junit5/docs/current/user-guide/)
