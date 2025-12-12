# Migration Testing Strategies

## Overview

Testing database migrations is critical to ensure schema changes work correctly, data is preserved, and rollbacks are safe. Migration testing should cover schema validation, data integrity, performance, and rollback procedures.

## Testing Levels

### Unit Tests

Test individual migration scripts in isolation:

```kotlin
// MigrationUnitTest.kt
@DataJpaTest
@AutoConfigureTestDatabase(replace = AutoConfigureTestDatabase.Replace.ANY)
class MigrationUnitTest {
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Test
    fun testCreateUsersTable() {
        // Execute migration
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                email VARCHAR(255) NOT NULL UNIQUE,
                name VARCHAR(255) NOT NULL,
                created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
            )
            """
        )
        
        // Verify table exists
        val tableExists = jdbcTemplate.queryForObject(
            """
            SELECT EXISTS (
                SELECT 1 FROM information_schema.tables 
                WHERE table_name = 'users'
            )
            """,
            Boolean::class.java
        ) ?: false
        
        assertTrue(tableExists, "Users table should exist")
    }
    
    @Test
    fun testAddStatusColumn() {
        // Setup: Create table first
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255) NOT NULL
            )
            """
        )
        
        // Execute migration
        jdbcTemplate.execute(
            "ALTER TABLE users ADD COLUMN status VARCHAR(20) DEFAULT 'active'"
        )
        
        // Verify column exists
        val columnExists = jdbcTemplate.queryForObject(
            """
            SELECT EXISTS (
                SELECT 1 FROM information_schema.columns 
                WHERE table_name = 'users' AND column_name = 'status'
            )
            """,
            Boolean::class.java
        ) ?: false
        
        assertTrue(columnExists, "Status column should exist")
    }
}
```

### Integration Tests

Test migrations with actual data:

```kotlin
// MigrationIntegrationTest.kt
@SpringBootTest
@Testcontainers
class MigrationIntegrationTest {
    
    companion object {
        @Container
        val postgres = PostgreSQLContainer<Nothing>("postgres:16")
            .withDatabaseName("testdb")
            .withUsername("testuser")
            .withPassword("testpass")
    }
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Autowired
    private lateinit var flyway: Flyway
    
    @Test
    fun testMigrationWithData() {
        // Insert test data
        jdbcTemplate.update(
            "INSERT INTO users (id, email, name) VALUES (?, ?, ?)",
            UUID.randomUUID(), "test@example.com", "Test User"
        )
        
        // Run migration
        flyway.migrate()
        
        // Verify data is preserved
        val count = jdbcTemplate.queryForObject(
            "SELECT COUNT(*) FROM users",
            Int::class.java
        ) ?: 0
        
        assertEquals(1, count, "Data should be preserved after migration")
    }
    
    @Test
    fun testDataMigration() {
        // Setup: Create old schema
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255),
                age_string VARCHAR(10)
            )
            """
        )
        
        // Insert test data
        jdbcTemplate.update(
            "INSERT INTO users (id, email, age_string) VALUES (?, ?, ?)",
            UUID.randomUUID(), "test@example.com", "25"
        )
        
        // Run migration (convert age_string to integer)
        jdbcTemplate.execute(
            """
            ALTER TABLE users ADD COLUMN age_new INTEGER;
            UPDATE users SET age_new = CAST(age_string AS INTEGER);
            """
        )
        
        // Verify data transformation
        val age = jdbcTemplate.queryForObject(
            "SELECT age_new FROM users LIMIT 1",
            Int::class.java
        )
        
        assertEquals(25, age, "Age should be converted to integer")
    }
}
```

### End-to-End Tests

Test complete migration workflow:

```kotlin
// MigrationE2ETest.kt
@SpringBootTest
@Testcontainers
class MigrationE2ETest {
    
    companion object {
        @Container
        val postgres = PostgreSQLContainer<Nothing>("postgres:16")
    }
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @Autowired
    private lateinit var flyway: Flyway
    
    @Test
    fun testCompleteUserMigration() {
        // 1. Create initial data
        val user = User(
            id = UUID.randomUUID(),
            email = "test@example.com",
            name = "Test User"
        )
        userRepository.save(user)
        
        // 2. Run migrations
        flyway.migrate()
        
        // 3. Verify data is accessible
        val retrievedUser = userRepository.findById(user.id)
        assertTrue(retrievedUser.isPresent, "User should be retrievable after migration")
        assertEquals("test@example.com", retrievedUser.get().email)
    }
}
```

## Testing Strategies

### Schema Validation Tests

```kotlin
// SchemaValidationTest.kt
@DataJpaTest
class SchemaValidationTest {
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Test
    fun testTableStructure() {
        val columns = getTableColumns("users")
        
        assertTrue(columns.contains("id"), "Table should have id column")
        assertTrue(columns.contains("email"), "Table should have email column")
        assertTrue(columns.contains("name"), "Table should have name column")
        assertTrue(columns.contains("created_at"), "Table should have created_at column")
    }
    
    @Test
    fun testConstraints() {
        val constraints = getTableConstraints("users")
        
        assertTrue(constraints.contains("PRIMARY KEY"), "Table should have primary key")
        assertTrue(constraints.contains("UNIQUE"), "Email should be unique")
    }
    
    @Test
    fun testIndexes() {
        val indexes = getTableIndexes("users")
        
        assertTrue(indexes.contains("idx_users_email"), "Email index should exist")
    }
    
    private fun getTableColumns(tableName: String): List<String> {
        return jdbcTemplate.queryForList(
            """
            SELECT column_name FROM information_schema.columns 
            WHERE table_name = ?
            """,
            String::class.java,
            tableName
        )
    }
    
    private fun getTableConstraints(tableName: String): List<String> {
        return jdbcTemplate.queryForList(
            """
            SELECT constraint_type FROM information_schema.table_constraints 
            WHERE table_name = ?
            """,
            String::class.java,
            tableName
        )
    }
    
    private fun getTableIndexes(tableName: String): List<String> {
        return jdbcTemplate.queryForList(
            """
            SELECT indexname FROM pg_indexes 
            WHERE tablename = ?
            """,
            String::class.java,
            tableName
        )
    }
}
```

### Data Integrity Tests

```kotlin
// DataIntegrityTest.kt
@DataJpaTest
class DataIntegrityTest {
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Test
    fun testReferentialIntegrity() {
        // Setup: Create tables with foreign key
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255)
            )
            """
        )
        
        jdbcTemplate.execute(
            """
            CREATE TABLE orders (
                id UUID PRIMARY KEY,
                user_id UUID NOT NULL REFERENCES users(id)
            )
            """
        )
        
        // Insert valid data
        val userId = UUID.randomUUID()
        jdbcTemplate.update(
            "INSERT INTO users (id, email) VALUES (?, ?)",
            userId, "test@example.com"
        )
        
        jdbcTemplate.update(
            "INSERT INTO orders (id, user_id) VALUES (?, ?)",
            UUID.randomUUID(), userId
        )
        
        // Verify referential integrity
        val orphanedOrders = jdbcTemplate.queryForObject(
            """
            SELECT COUNT(*) FROM orders o
            WHERE NOT EXISTS (SELECT 1 FROM users u WHERE u.id = o.user_id)
            """,
            Int::class.java
        ) ?: 0
        
        assertEquals(0, orphanedOrders, "No orphaned orders should exist")
    }
    
    @Test
    fun testDataConsistency() {
        // Setup: Create table with constraints
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255) NOT NULL,
                age INTEGER CHECK (age >= 0 AND age <= 150)
            )
            """
        )
        
        // Insert valid data
        jdbcTemplate.update(
            "INSERT INTO users (id, email, age) VALUES (?, ?, ?)",
            UUID.randomUUID(), "test@example.com", 25
        )
        
        // Verify constraint
        val invalidUsers = jdbcTemplate.queryForObject(
            "SELECT COUNT(*) FROM users WHERE age < 0 OR age > 150",
            Int::class.java
        ) ?: 0
        
        assertEquals(0, invalidUsers, "No invalid ages should exist")
    }
}
```

### Performance Tests

```kotlin
// MigrationPerformanceTest.kt
@SpringBootTest
@Testcontainers
class MigrationPerformanceTest {
    
    companion object {
        @Container
        val postgres = PostgreSQLContainer<Nothing>("postgres:16")
    }
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Test
    fun testMigrationPerformance() {
        // Setup: Create large table
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255),
                name VARCHAR(255)
            )
            """
        )
        
        // Insert 100,000 rows
        for (i in 0 until 100000) {
            jdbcTemplate.update(
                "INSERT INTO users (id, email, name) VALUES (?, ?, ?)",
                UUID.randomUUID(),
                "user$i@example.com",
                "User $i"
            )
        }
        
        // Measure migration time
        val startTime = System.currentTimeMillis()
        
        jdbcTemplate.execute(
            "ALTER TABLE users ADD COLUMN status VARCHAR(20) DEFAULT 'active'"
        )
        
        val endTime = System.currentTimeMillis()
        val duration = endTime - startTime
        
        // Assert migration completes in reasonable time (< 5 seconds)
        assertTrue(duration < 5000, "Migration should complete in < 5 seconds, took ${duration}ms")
    }
    
    @Test
    fun testIndexCreationPerformance() {
        // Setup: Create table with data
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255)
            )
            """
        )
        
        // Insert 100,000 rows
        for (i in 0 until 100000) {
            jdbcTemplate.update(
                "INSERT INTO users (id, email) VALUES (?, ?)",
                UUID.randomUUID(),
                "user$i@example.com"
            )
        }
        
        // Measure index creation time
        val startTime = System.currentTimeMillis()
        
        jdbcTemplate.execute(
            "CREATE INDEX CONCURRENTLY idx_users_email ON users(email)"
        )
        
        val endTime = System.currentTimeMillis()
        val duration = endTime - startTime
        
        logger.info("Index creation took ${duration}ms")
    }
}
```

### Rollback Tests

```kotlin
// RollbackTest.kt
@SpringBootTest
@Testcontainers
class RollbackTest {
    
    companion object {
        @Container
        val postgres = PostgreSQLContainer<Nothing>("postgres:16")
    }
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Test
    fun testRollbackRestoresSchema() {
        // Setup: Create initial table
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255)
            )
            """
        )
        
        // Get initial schema
        val initialColumns = getTableColumns("users")
        
        // Apply migration
        jdbcTemplate.execute(
            "ALTER TABLE users ADD COLUMN status VARCHAR(20)"
        )
        
        // Verify migration applied
        val migratedColumns = getTableColumns("users")
        assertTrue(migratedColumns.contains("status"), "Status column should exist after migration")
        
        // Rollback migration
        jdbcTemplate.execute(
            "ALTER TABLE users DROP COLUMN status"
        )
        
        // Verify rollback
        val rolledBackColumns = getTableColumns("users")
        assertEquals(initialColumns, rolledBackColumns, "Schema should be restored after rollback")
    }
    
    @Test
    fun testRollbackRestoresData() {
        // Setup: Create table and insert data
        jdbcTemplate.execute(
            """
            CREATE TABLE users (
                id UUID PRIMARY KEY,
                email VARCHAR(255)
            )
            """
        )
        
        val userId = UUID.randomUUID()
        jdbcTemplate.update(
            "INSERT INTO users (id, email) VALUES (?, ?)",
            userId, "test@example.com"
        )
        
        // Get initial data
        val initialData = jdbcTemplate.queryForObject(
            "SELECT email FROM users WHERE id = ?",
            String::class.java,
            userId
        )
        
        // Apply and rollback migration
        jdbcTemplate.execute("ALTER TABLE users ADD COLUMN status VARCHAR(20)")
        jdbcTemplate.execute("ALTER TABLE users DROP COLUMN status")
        
        // Verify data is preserved
        val rolledBackData = jdbcTemplate.queryForObject(
            "SELECT email FROM users WHERE id = ?",
            String::class.java,
            userId
        )
        
        assertEquals(initialData, rolledBackData, "Data should be preserved after rollback")
    }
    
    private fun getTableColumns(tableName: String): List<String> {
        return jdbcTemplate.queryForList(
            """
            SELECT column_name FROM information_schema.columns 
            WHERE table_name = ? ORDER BY ordinal_position
            """,
            String::class.java,
            tableName
        )
    }
}
```

## Testing with Testcontainers

### PostgreSQL Container Setup

```kotlin
// PostgreSQLTestContainer.kt
@SpringBootTest
@Testcontainers
class PostgreSQLTestContainer {
    
    companion object {
        @Container
        val postgres = PostgreSQLContainer<Nothing>("postgres:16")
            .withDatabaseName("testdb")
            .withUsername("testuser")
            .withPassword("testpass")
            .withInitScript("init.sql")
        
        @DynamicPropertySource
        @JvmStatic
        fun properties(registry: DynamicPropertyRegistry) {
            registry.add("spring.datasource.url", postgres::getJdbcUrl)
            registry.add("spring.datasource.username", postgres::getUsername)
            registry.add("spring.datasource.password", postgres::getPassword)
        }
    }
    
    @Autowired
    private lateinit var jdbcTemplate: JdbcTemplate
    
    @Test
    fun testWithRealDatabase() {
        // Test with real PostgreSQL database
        val result = jdbcTemplate.queryForObject(
            "SELECT 1",
            Int::class.java
        )
        
        assertEquals(1, result)
    }
}
```

## Testing Checklist

- [ ] Schema validation tests pass
- [ ] Data integrity tests pass
- [ ] Performance tests pass (migration time acceptable)
- [ ] Rollback tests pass
- [ ] Forward compatibility tests pass
- [ ] Backward compatibility tests pass
- [ ] Multi-tenant migration tests pass
- [ ] Concurrent migration tests pass
- [ ] Error handling tests pass
- [ ] Monitoring/logging tests pass

## Best Practices Summary

1. **Test Early**: Test migrations during development
2. **Test in Staging**: Always test in staging before production
3. **Test Rollback**: Always test rollback procedure
4. **Test Data**: Test with realistic data volumes
5. **Test Performance**: Ensure migrations complete in acceptable time
6. **Test Compatibility**: Test forward and backward compatibility
7. **Automate Tests**: Automate migration testing in CI/CD
8. **Document Tests**: Document test scenarios and expected results
9. **Monitor Tests**: Monitor test results and failures
10. **Iterate**: Improve tests based on production issues

## References

- [Testcontainers Documentation](https://www.testcontainers.org/)
- [Spring Boot Testing](https://spring.io/guides/gs/testing-web/)
- [Database Testing Best Practices](https://www.liquibase.com/get-started/best-practices)
