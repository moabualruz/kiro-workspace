package {{package}}.domain.events

import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.databind.SerializationFeature
import com.fasterxml.jackson.datatype.jsr310.JavaTimeModule
import com.fasterxml.jackson.module.kotlin.KotlinModule
import com.fasterxml.jackson.module.kotlin.readValue

/**
 * Serializer for domain events supporting multiple formats.
 *
 * Supported Formats:
 * - JSON: Human-readable, good for debugging, widely supported
 * - Avro: Compact binary, strong schema evolution, requires schema registry
 * - Protobuf: Compact binary, fast, requires code generation
 *
 * Format Selection Guidelines:
 * - JSON: Default choice for simplicity and debugging
 * - Avro: When schema evolution and compactness are critical (Kafka with Schema Registry)
 * - Protobuf: When performance and compactness are critical (gRPC, high-throughput systems)
 *
 * @see <a href="https://www.javacodegeeks.com/2025/06/schema-evolution-in-apache-avro-protobuf-and-json-schema.html">Schema Evolution Comparison</a>
 */
interface EventSerializer {
    /**
     * Serialize an event to bytes.
     */
    fun serialize(event: DomainEvent): ByteArray

    /**
     * Deserialize bytes to an event.
     */
    fun <T : DomainEvent> deserialize(data: ByteArray, eventClass: Class<T>): T

    /**
     * Serialize an event to a string (for JSON format).
     */
    fun serializeToString(event: DomainEvent): String

    /**
     * Deserialize a string to an event (for JSON format).
     */
    fun <T : DomainEvent> deserializeFromString(data: String, eventClass: Class<T>): T
}

/**
 * JSON-based event serializer using Jackson.
 *
 * Advantages:
 * - Human-readable for debugging
 * - No code generation required
 * - Widely supported
 * - Good for development and testing
 *
 * Disadvantages:
 * - Larger payload size compared to binary formats
 * - Slower serialization/deserialization
 * - Weaker schema evolution support
 *
 * Configuration:
 * - ISO-8601 date/time format
 * - Pretty printing disabled for production
 * - Null values included for clarity
 */
class JsonEventSerializer(
    private val objectMapper: ObjectMapper = createDefaultObjectMapper()
) : EventSerializer {

    override fun serialize(event: DomainEvent): ByteArray {
        return objectMapper.writeValueAsBytes(event)
    }

    override fun <T : DomainEvent> deserialize(data: ByteArray, eventClass: Class<T>): T {
        return objectMapper.readValue(data, eventClass)
    }

    override fun serializeToString(event: DomainEvent): String {
        return objectMapper.writeValueAsString(event)
    }

    override fun <T : DomainEvent> deserializeFromString(data: String, eventClass: Class<T>): T {
        return objectMapper.readValue(data, eventClass)
    }

    companion object {
        fun createDefaultObjectMapper(): ObjectMapper {
            return ObjectMapper().apply {
                registerModule(KotlinModule.Builder().build())
                registerModule(JavaTimeModule())
                disable(SerializationFeature.WRITE_DATES_AS_TIMESTAMPS)
                disable(SerializationFeature.INDENT_OUTPUT) // Disable pretty printing for production
            }
        }
    }
}

/**
 * Event envelope for serialization with metadata.
 *
 * This wrapper adds metadata to events for:
 * - Event type identification (for polymorphic deserialization)
 * - Schema version tracking
 * - Correlation and causation tracking
 * - Tenant isolation
 *
 * Kafka Message Structure:
 * - Key: tenantId (for partitioning by tenant)
 * - Value: EventEnvelope (serialized)
 * - Headers: correlationId, causationId, source
 */
data class EventEnvelope(
    val eventType: String,
    val eventVersion: Int,
    val tenantId: String,
    val aggregateId: String,
    val aggregateType: String,
    val occurredAt: String, // ISO-8601 format
    val payload: String, // JSON-serialized event
    val metadata: Map<String, String> = emptyMap()
) {
    companion object {
        fun from(event: DomainEvent, serializer: EventSerializer): EventEnvelope {
            return EventEnvelope(
                eventType = event.eventType,
                eventVersion = event.version,
                tenantId = event.tenantId.toString(),
                aggregateId = event.aggregateId.toString(),
                aggregateType = event.aggregateType,
                occurredAt = event.occurredAt.toString(),
                payload = serializer.serializeToString(event)
            )
        }
    }
}

/**
 * Event type registry for mapping event types to classes.
 *
 * Required for polymorphic deserialization when event type is determined at runtime.
 *
 * Usage:
 * ```kotlin
 * val registry = EventTypeRegistry()
 * registry.register("UserCreated", UserCreatedEvent::class.java)
 * registry.register("OrderPlaced", OrderPlacedEvent::class.java)
 *
 * val eventClass = registry.getEventClass("UserCreated")
 * val event = serializer.deserialize(data, eventClass)
 * ```
 */
class EventTypeRegistry {
    private val typeToClass = mutableMapOf<String, Class<out DomainEvent>>()
    private val classToType = mutableMapOf<Class<out DomainEvent>, String>()

    fun register(eventType: String, eventClass: Class<out DomainEvent>) {
        typeToClass[eventType] = eventClass
        classToType[eventClass] = eventType
    }

    fun getEventClass(eventType: String): Class<out DomainEvent> {
        return typeToClass[eventType]
            ?: throw IllegalArgumentException("Unknown event type: $eventType")
    }

    fun getEventType(eventClass: Class<out DomainEvent>): String {
        return classToType[eventClass]
            ?: throw IllegalArgumentException("Unknown event class: ${eventClass.name}")
    }

    fun isRegistered(eventType: String): Boolean {
        return typeToClass.containsKey(eventType)
    }
}

/**
 * Exception thrown when event serialization fails.
 */
class EventSerializationException(
    message: String,
    cause: Throwable? = null
) : RuntimeException(message, cause)

/**
 * Exception thrown when event deserialization fails.
 */
class EventDeserializationException(
    message: String,
    cause: Throwable? = null
) : RuntimeException(message, cause)
