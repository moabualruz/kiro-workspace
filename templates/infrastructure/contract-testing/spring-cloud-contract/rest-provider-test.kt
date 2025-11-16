package {{package}}.contract

import org.junit.jupiter.api.BeforeEach
import org.springframework.beans.factory.annotation.Autowired
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.cloud.contract.verifier.messaging.boot.AutoConfigureMessageVerifier
import org.springframework.test.context.ActiveProfiles
import org.springframework.test.web.servlet.MockMvc

/**
 * Spring Cloud Contract - Provider Test Base Class
 *
 * This base class is used by Spring Cloud Contract to generate provider tests
 * from the contract definitions (Groovy DSL files).
 *
 * Key Concepts:
 * - Provider: The service providing the API (this service)
 * - Contract: The agreement between consumer and provider
 * - Generated Tests: Spring Cloud Contract generates tests from contracts
 * - Verification: Tests verify provider implements contracts
 *
 * Workflow:
 * 1. Define contracts in src/test/resources/contracts/
 * 2. Spring Cloud Contract generates test methods
 * 3. Each test method verifies one contract interaction
 * 4. Tests use this base class for setup
 * 5. Run tests to verify provider implements contracts
 *
 * Best Practices:
 * - Use real service implementation (not mocks)
 * - Set up test data matching contract expectations
 * - Verify all interactions defined in contracts
 * - Keep test data minimal and focused
 */
@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.MOCK)
@AutoConfigureMockMvc
@AutoConfigureMessageVerifier
@ActiveProfiles("test")
class ContractTestBase {

    @Autowired
    protected lateinit var mockMvc: MockMvc

    @Autowired
    protected lateinit var userService: UserService

    @Autowired
    protected lateinit var userRepository: UserRepository

    @Autowired
    protected lateinit var tenantRepository: TenantRepository

    /**
     * Set up test data before each test
     *
     * This method:
     * 1. Creates test users
     * 2. Creates test tenants
     * 3. Prepares the service for contract verification
     *
     * The generated tests will use this setup to verify contracts.
     */
    @BeforeEach
    fun setUp() {
        // Clear existing data
        userRepository.deleteAll()
        tenantRepository.deleteAll()

        // Create test tenant
        val tenant = Tenant(
            id = "tenant-123",
            name = "Test Tenant"
        )
        tenantRepository.save(tenant)

        // Create test user with id 123 (from contract)
        val user = User(
            id = 123,
            name = "John Doe",
            email = "john@example.com",
            tenantId = "tenant-123",
            createdAt = "2024-01-15T10:30:00Z"
        )
        userRepository.save(user)
    }

    /**
     * Clean up test data after each test
     *
     * Optional: Clean up test data if needed
     */
    fun tearDown() {
        userRepository.deleteAll()
        tenantRepository.deleteAll()
    }
}

/**
 * Generated Test Example
 *
 * Spring Cloud Contract generates tests like this from contracts:
 *
 * @Test
 * fun testGetUserById() {
 *     // Generated from: get-user-by-id.groovy
 *     mockMvc.perform(
 *         get("/api/users/123")
 *             .header("Accept", "application/json")
 *     )
 *     .andExpect(status().isOk())
 *     .andExpect(jsonPath("$.id").value(123))
 *     .andExpect(jsonPath("$.name").value("John Doe"))
 *     .andExpect(jsonPath("$.email").value("john@example.com"))
 * }
 *
 * @Test
 * fun testCreateUser() {
 *     // Generated from: create-user.groovy
 *     mockMvc.perform(
 *         post("/api/users")
 *             .header("X-Tenant-ID", "tenant-123")
 *             .contentType(MediaType.APPLICATION_JSON)
 *             .content("""{"name":"Jane Smith","email":"jane@example.com"}""")
 *     )
 *     .andExpect(status().isCreated())
 *     .andExpect(jsonPath("$.id").value(456))
 *     .andExpect(jsonPath("$.name").value("Jane Smith"))
 * }
 */

/**
 * Multi-Tenant Test Setup
 *
 * When verifying contracts in a multi-tenant system:
 *
 * 1. Create test tenants in setUp()
 * 2. Create test data per tenant
 * 3. Verify tenant isolation in responses
 * 4. Test tenant-specific error cases
 *
 * Example:
 * - Contract includes X-Tenant-ID header
 * - Response includes tenant-specific data
 * - Verify tenant cannot access other tenant's data
 */

/**
 * Configuration for Spring Cloud Contract Provider Tests
 *
 * Add to build.gradle.kts:
 *
 * plugins {
 *     id 'spring-cloud-contract'
 * }
 *
 * dependencies {
 *     testImplementation 'org.springframework.cloud:spring-cloud-starter-contract-verifier'
 * }
 *
 * contracts {
 *     testFramework = 'JUNIT5'
 *     baseClassForTests = 'com.example.contract.ContractTestBase'
 *     contractsDslDir = 'src/test/resources/contracts'
 *     generatedTestSourcesDir = 'src/test/java'
 * }
 *
 * Run: ./gradlew generateContractTests
 * Verify: ./gradlew contractTest
 */

/**
 * Stub Generation Configuration
 *
 * Add to build.gradle.kts to publish stubs:
 *
 * plugins {
 *     id 'maven-publish'
 * }
 *
 * publishing {
 *     publications {
 *         stubs(MavenPublication) {
 *             artifact tasks.named('verifierStubsJar')
 *         }
 *     }
 * }
 *
 * Run: ./gradlew publishStubs
 */

/**
 * CI/CD Integration Example
 *
 * GitHub Actions workflow:
 *
 * name: Provider Contract Tests
 * on: [push, pull_request]
 *
 * jobs:
 *   verify:
 *     runs-on: ubuntu-latest
 *     steps:
 *       - uses: actions/checkout@v3
 *       - name: Generate contract tests
 *         run: ./gradlew generateContractTests
 *       - name: Run provider contract tests
 *         run: ./gradlew contractTest
 *       - name: Publish stubs
 *         run: ./gradlew publishStubs
 */

// Placeholder classes for demonstration
data class User(
    val id: Int,
    val name: String,
    val email: String,
    val tenantId: String,
    val createdAt: String
)

data class Tenant(
    val id: String,
    val name: String
)

interface UserService {
    fun getUserById(id: Int): User?
    fun createUser(name: String, email: String): User
    fun updateUser(id: Int, name: String, email: String): User?
    fun deleteUser(id: Int): Boolean
    fun listUsers(page: Int, size: Int): List<User>
}

interface UserRepository {
    fun save(user: User)
    fun findById(id: Int): User?
    fun deleteAll()
    fun findAll(): List<User>
}

interface TenantRepository {
    fun save(tenant: Tenant)
    fun findById(id: String): Tenant?
    fun deleteAll()
}
