package {{package}}.contract.pact

import au.com.dius.pact.provider.junit5.HttpTestTarget
import au.com.dius.pact.provider.junit5.PactVerificationContext
import au.com.dius.pact.provider.junit5.PactVerificationInvocationContextProvider
import au.com.dius.pact.provider.junitsupport.Provider
import au.com.dius.pact.provider.junitsupport.loader.PactBroker
import org.junit.jupiter.api.BeforeEach
import org.junit.jupiter.api.TestTemplate
import org.junit.jupiter.api.extension.ExtendWith
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.boot.test.web.server.LocalServerPort
import org.springframework.test.context.ActiveProfiles

/**
 * Pact Provider Contract Test for REST API
 *
 * This test verifies that the provider service correctly implements
 * the contracts defined by consumers.
 *
 * Key Concepts:
 * - Provider: The service providing the API (this service)
 * - Consumer: The service consuming the API (external service)
 * - Contract: The agreement between consumer and provider
 * - Verification: Confirming provider implements the contract
 *
 * Workflow:
 * 1. Load contracts from Pact Broker
 * 2. Start provider service
 * 3. Replay each interaction from the contract
 * 4. Verify provider responds correctly
 * 5. Publish verification results to Pact Broker
 *
 * Best Practices:
 * - Use real service implementation (not mocks)
 * - Set up test data matching contract expectations
 * - Verify all interactions defined in contracts
 * - Publish results to Pact Broker
 * - Run in CI/CD pipeline
 */
@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
@ActiveProfiles("test")
@Provider("{{ProviderServiceName}}")
@PactBroker(
    host = "\${PACT_BROKER_HOST:localhost}",
    port = "\${PACT_BROKER_PORT:8080}",
    scheme = "\${PACT_BROKER_SCHEME:http}",
    authentication = "@pactBrokerAuth"
)
class {{ServiceName}}ProviderContractTest {

    @LocalServerPort
    private var port: Int = 0

    /**
     * Set up the provider service for contract verification
     *
     * This method:
     * 1. Configures the HTTP target (provider service URL)
     * 2. Sets up test data
     * 3. Prepares the service for contract verification
     */
    @BeforeEach
    fun setUp(context: PactVerificationContext) {
        // Configure the provider service URL
        context.target = HttpTestTarget("localhost", port, "http")

        // Set up test data matching contract expectations
        setupTestData()
    }

    /**
     * Verify all contracts from Pact Broker
     *
     * This test template:
     * 1. Loads all contracts for this provider from Pact Broker
     * 2. Replays each interaction
     * 3. Verifies the provider responds correctly
     * 4. Reports results back to Pact Broker
     *
     * The @TestTemplate annotation with PactVerificationInvocationContextProvider
     * generates a test for each interaction in the contracts.
     */
    @TestTemplate
    @ExtendWith(PactVerificationInvocationContextProvider::class)
    fun verifyPact(context: PactVerificationContext) {
        context.verifyInteraction()
    }

    /**
     * Set up test data for contract verification
     *
     * This method prepares the database and service state
     * to match the expectations defined in the contracts.
     *
     * Example:
     * - Create test users
     * - Set up test tenants
     * - Configure test data
     */
    private fun setupTestData() {
        // Create test user with id 123 (from contract)
        val user = User(
            id = 123,
            name = "John Doe",
            email = "john@example.com",
            tenantId = "tenant-123",
            createdAt = "2024-01-15T10:30:00Z"
        )
        userRepository.save(user)

        // Create test tenant
        val tenant = Tenant(
            id = "tenant-123",
            name = "Test Tenant"
        )
        tenantRepository.save(tenant)
    }

    /**
     * Clean up test data after verification
     *
     * Optional: Clean up test data if needed
     */
    fun tearDown() {
        userRepository.deleteAll()
        tenantRepository.deleteAll()
    }
}

/**
 * Alternative: Load contracts from local files instead of Pact Broker
 *
 * Use this if you don't have a Pact Broker set up yet.
 *
 * @PactFolder("target/pacts")
 * class {{ServiceName}}ProviderContractTest {
 *     // Same implementation as above
 * }
 */

/**
 * Alternative: Load contracts from specific consumer
 *
 * Use this to verify contracts from a specific consumer only.
 *
 * @PactBroker(
 *     host = "localhost",
 *     port = "8080",
 *     consumerVersionSelectors = [
 *         @VersionSelector(tag = "main")
 *     ]
 * )
 * class {{ServiceName}}ProviderContractTest {
 *     // Same implementation as above
 * }
 */

/**
 * Multi-Tenant Considerations
 *
 * When verifying contracts in a multi-tenant system:
 *
 * 1. Include tenant ID in test data setup
 * 2. Verify tenant isolation in responses
 * 3. Test tenant-specific error cases
 * 4. Ensure contracts include tenant context
 *
 * Example:
 * - Contract includes X-Tenant-ID header
 * - Response includes tenant-specific data
 * - Verify tenant cannot access other tenant's data
 */

/**
 * Configuration for Pact Provider Tests
 *
 * Add to build.gradle.kts:
 *
 * dependencies {
 *     testImplementation 'au.com.dius.pact.provider:junit5:4.6.0'
 * }
 *
 * Publishing verification results to Pact Broker:
 *
 * Add to build.gradle.kts:
 *
 * plugins {
 *     id 'au.com.dius.pact' version '4.6.0'
 * }
 *
 * pact {
 *     broker {
 *         pactBrokerUrl = System.getenv('PACT_BROKER_URL') ?: 'http://localhost:8080'
 *         pactBrokerToken = System.getenv('PACT_BROKER_TOKEN') ?: ''
 *     }
 *     publish {
 *         pactDirectory = 'target/pacts'
 *         consumerVersion = System.getenv('GIT_COMMIT') ?: 'unknown'
 *         tags = ['main']
 *     }
 * }
 *
 * Run: ./gradlew pactVerify
 * Publish: ./gradlew pactPublishResults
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
 *       - name: Run provider contract tests
 *         run: ./gradlew pactVerify
 *         env:
 *           PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
 *           PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}
 *       - name: Publish verification results
 *         run: ./gradlew pactPublishResults
 *         env:
 *           PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
 *           PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}
 *           GIT_COMMIT: ${{ github.sha }}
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

// Placeholder repositories
interface UserRepository {
    fun save(user: User)
    fun deleteAll()
}

interface TenantRepository {
    fun save(tenant: Tenant)
    fun deleteAll()
}

// These would be injected in real implementation
val userRepository: UserRepository = TODO()
val tenantRepository: TenantRepository = TODO()
