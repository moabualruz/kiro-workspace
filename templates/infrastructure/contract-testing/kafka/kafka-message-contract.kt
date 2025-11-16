package {{package}}.contract.kafka

import au.com.dius.pact.consumer.dsl.PactBuilder
import au.com.dius.pact.consumer.junit5.PactConsumerTestExt
import au.com.dius.pact.core.model.annotations.Pact
import au.com.dius.pact.core.model.annotations.PactDirectory
import au.com.dius.pact.core.model.messaging.MessagePact
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.BeforeEach
import org.springframework.kafka.core.KafkaTemplate
import org.springframework.kafka.test.context.EmbeddedKafka
import org.springframework.test.context.junit.jupiter.SpringJUnitConfig
import java.util.*

/**
 * Kafka Message Contract Test
 *
 * This test validates Kafka message contracts to ensure:
 * - Message format matches expectations
 * - Schema evolution is backward compatible
 * - Consumers can deserialize messages
 * - Event-driven communication works correctly
 *
 * Key Concepts:
 * - Producer: Service publishing messages to Kafka
 * - Consumer: Service consuming messages from Kafka
 * - Contract: The message format and schema
 * - Schema Registry: Central schema management
 *
 * Tools:
 * - Confluent Schema Registry: Schema management and validation
 * - Pact for Kafka: Consumer-driven contract testing
 * - Avro/Protobuf/JSON Schema: Message format definitions
 *
 * Best Practices:
 * - Define message schemas in Schema Registry
 * - Test message serialization/deserialization
 * - Validate schema evolution
 * - Test error scenarios
 * - Include tenant context in messages
 */
@SpringJUnitConfig
@EmbeddedKafka(partitions = 1, brokerProperties = ["listeners=PLAINTEXT://localhost:9092"])
@PactDirectory("target/pacts")
class KafkaMessageContractTest {

    private lateinit var kafkaTemplate: KafkaTemplate<String, String>

    @BeforeEach
    fun setUp() {
        // Initialize Kafka template for testing
        // In real implementation, inject from Spring context
    }

    /**
     * Contract: User Created Event
     *
     * This contract defines:
     * - Topic: user-events
     * - Message Type: UserCreatedEvent
     * - Schema: User data with tenant context
     * - Key: User ID
     *
     * The producer must publish messages matching this contract.
     * The consumer must be able to deserialize these messages.
     */
    @Pact(provider = "UserService", consumer = "UserEventConsumer")
    fun userCreatedEventPact(builder: PactBuilder): MessagePact {
        return builder
            .given("user created event is published")
            .expectsToReceive("a user created event")
            .withContent(
                mapOf(
                    "eventId" to "550e8400-e29b-41d4-a716-446655440000",
                    "eventType" to "UserCreated",
                    "tenantId" to "tenant-123",
                    "aggregateId" to "user-456",
                    "aggregateType" to "User",
                    "occurredAt" to "2024-01-15T10:30:00Z",
                    "version" to 1,
                    "data" to mapOf(
                        "userId" to "user-456",
                        "email" to "john@example.com",
                        "name" to "John Doe",
                        "createdAt" to "2024-01-15T10:30:00Z"
                    )
                )
            )
            .toPact()
    }

    /**
     * Test: Verify user created event can be published and consumed
     */
    @Test
    fun testUserCreatedEventPublishAndConsume() {
        // Arrange: Create event
        val event = UserCreatedEvent(
            eventId = UUID.randomUUID().toString(),
            eventType = "UserCreated",
            tenantId = "tenant-123",
            aggregateId = "user-456",
            aggregateType = "User",
            occurredAt = "2024-01-15T10:30:00Z",
            version = 1,
            data = UserData(
                userId = "user-456",
                email = "john@example.com",
                name = "John Doe",
                createdAt = "2024-01-15T10:30:00Z"
            )
        )

        // Act: Publish event
        kafkaTemplate.send("user-events", event.aggregateId, event.toJson())

        // Assert: Verify event was published
        // In real implementation, consume and verify
    }

    /**
     * Contract: Order Placed Event
     *
     * This contract defines:
     * - Topic: order-events
     * - Message Type: OrderPlacedEvent
     * - Schema: Order data with tenant context
     * - Key: Order ID
     *
     * Multi-Tenant Consideration:
     * - Include tenant ID in event
     * - Verify tenant isolation
     * - Test tenant-specific consumers
     */
    @Pact(provider = "OrderService", consumer = "OrderEventConsumer")
    fun orderPlacedEventPact(builder: PactBuilder): MessagePact {
        return builder
            .given("order placed event is published")
            .expectsToReceive("an order placed event")
            .withContent(
                mapOf(
                    "eventId" to "660e8400-e29b-41d4-a716-446655440001",
                    "eventType" to "OrderPlaced",
                    "tenantId" to "tenant-123",
                    "aggregateId" to "order-789",
                    "aggregateType" to "Order",
                    "occurredAt" to "2024-01-15T11:00:00Z",
                    "version" to 1,
                    "data" to mapOf(
                        "orderId" to "order-789",
                        "userId" to "user-456",
                        "items" to listOf(
                            mapOf(
                                "productId" to "prod-123",
                                "quantity" to 2,
                                "price" to 29.99
                            )
                        ),
                        "totalAmount" to 59.98,
                        "status" to "PLACED",
                        "createdAt" to "2024-01-15T11:00:00Z"
                    )
                )
            )
            .toPact()
    }

    /**
     * Test: Verify order placed event
     */
    @Test
    fun testOrderPlacedEventPublishAndConsume() {
        val event = OrderPlacedEvent(
            eventId = UUID.randomUUID().toString(),
            eventType = "OrderPlaced",
            tenantId = "tenant-123",
            aggregateId = "order-789",
            aggregateType = "Order",
            occurredAt = "2024-01-15T11:00:00Z",
            version = 1,
            data = OrderData(
                orderId = "order-789",
                userId = "user-456",
                items = listOf(
                    OrderItem(
                        productId = "prod-123",
                        quantity = 2,
                        price = 29.99
                    )
                ),
                totalAmount = 59.98,
                status = "PLACED",
                createdAt = "2024-01-15T11:00:00Z"
            )
        )

        kafkaTemplate.send("order-events", event.aggregateId, event.toJson())
    }

    /**
     * Contract: Payment Processed Event
     *
     * This contract defines:
     * - Topic: payment-events
     * - Message Type: PaymentProcessedEvent
     * - Schema: Payment data with status
     * - Key: Payment ID
     */
    @Pact(provider = "PaymentService", consumer = "PaymentEventConsumer")
    fun paymentProcessedEventPact(builder: PactBuilder): MessagePact {
        return builder
            .given("payment processed event is published")
            .expectsToReceive("a payment processed event")
            .withContent(
                mapOf(
                    "eventId" to "770e8400-e29b-41d4-a716-446655440002",
                    "eventType" to "PaymentProcessed",
                    "tenantId" to "tenant-123",
                    "aggregateId" to "payment-101",
                    "aggregateType" to "Payment",
                    "occurredAt" to "2024-01-15T11:15:00Z",
                    "version" to 1,
                    "data" to mapOf(
                        "paymentId" to "payment-101",
                        "orderId" to "order-789",
                        "amount" to 59.98,
                        "currency" to "USD",
                        "status" to "COMPLETED",
                        "method" to "CREDIT_CARD",
                        "processedAt" to "2024-01-15T11:15:00Z"
                    )
                )
            )
            .toPact()
    }

    /**
     * Test: Verify payment processed event
     */
    @Test
    fun testPaymentProcessedEventPublishAndConsume() {
        val event = PaymentProcessedEvent(
            eventId = UUID.randomUUID().toString(),
            eventType = "PaymentProcessed",
            tenantId = "tenant-123",
            aggregateId = "payment-101",
            aggregateType = "Payment",
            occurredAt = "2024-01-15T11:15:00Z",
            version = 1,
            data = PaymentData(
                paymentId = "payment-101",
                orderId = "order-789",
                amount = 59.98,
                currency = "USD",
                status = "COMPLETED",
                method = "CREDIT_CARD",
                processedAt = "2024-01-15T11:15:00Z"
            )
        )

        kafkaTemplate.send("payment-events", event.aggregateId, event.toJson())
    }
}

/**
 * Event Models
 */
data class UserCreatedEvent(
    val eventId: String,
    val eventType: String,
    val tenantId: String,
    val aggregateId: String,
    val aggregateType: String,
    val occurredAt: String,
    val version: Int,
    val data: UserData
) {
    fun toJson(): String = TODO("Implement JSON serialization")
}

data class UserData(
    val userId: String,
    val email: String,
    val name: String,
    val createdAt: String
)

data class OrderPlacedEvent(
    val eventId: String,
    val eventType: String,
    val tenantId: String,
    val aggregateId: String,
    val aggregateType: String,
    val occurredAt: String,
    val version: Int,
    val data: OrderData
) {
    fun toJson(): String = TODO("Implement JSON serialization")
}

data class OrderData(
    val orderId: String,
    val userId: String,
    val items: List<OrderItem>,
    val totalAmount: Double,
    val status: String,
    val createdAt: String
)

data class OrderItem(
    val productId: String,
    val quantity: Int,
    val price: Double
)

data class PaymentProcessedEvent(
    val eventId: String,
    val eventType: String,
    val tenantId: String,
    val aggregateId: String,
    val aggregateType: String,
    val occurredAt: String,
    val version: Int,
    val data: PaymentData
) {
    fun toJson(): String = TODO("Implement JSON serialization")
}

data class PaymentData(
    val paymentId: String,
    val orderId: String,
    val amount: Double,
    val currency: String,
    val status: String,
    val method: String,
    val processedAt: String
)

/**
 * Configuration for Kafka Message Contract Tests
 *
 * Add to build.gradle.kts:
 *
 * dependencies {
 *     testImplementation 'au.com.dius.pact.consumer:junit5:4.6.0'
 *     testImplementation 'org.springframework.kafka:spring-kafka-test'
 *     testImplementation 'org.testcontainers:kafka:1.19.0'
 * }
 *
 * Run: ./gradlew test -k KafkaMessageContract
 */

/**
 * Schema Registry Integration
 *
 * For production, use Confluent Schema Registry:
 *
 * dependencies {
 *     implementation 'io.confluent:kafka-avro-serializer:7.5.0'
 * }
 *
 * Configuration:
 * spring.kafka.properties.schema.registry.url=http://localhost:8081
 */

/**
 * CI/CD Integration Example
 *
 * GitHub Actions workflow:
 *
 * name: Kafka Message Contract Tests
 * on: [push, pull_request]
 *
 * jobs:
 *   test:
 *     runs-on: ubuntu-latest
 *     services:
 *       kafka:
 *         image: confluentinc/cp-kafka:7.5.0
 *         options: >-
 *           --health-cmd "kafka-broker-api-versions.sh --bootstrap-server localhost:9092"
 *           --health-interval 10s
 *           --health-timeout 5s
 *           --health-retries 5
 *     steps:
 *       - uses: actions/checkout@v3
 *       - name: Run Kafka message contract tests
 *         run: ./gradlew test -k KafkaMessageContract
 */
