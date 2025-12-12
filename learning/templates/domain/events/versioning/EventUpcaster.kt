package {{package}}.domain.events.versioning

import {{package}}.domain.events.DomainEvent
import {{package}}.domain.events.EventSerializer
import org.slf4j.LoggerFactory

/**
 * Interface for upcasting events from old versions to new versions.
 *
 * Event Versioning Strategies:
 * 1. Add version in event name: UserCreatedV1, UserCreatedV2
 * 2. Add version in event payload/metadata: version field
 * 3. Use separate streams/topics: events.user.created.v1, events.user.created.v2
 * 4. Use schema registry with schema ID
 *
 * Upcasting:
 * - Transform old event versions to new versions
 * - Maintain backward compatibility
 * - Enable schema evolution without breaking consumers
 *
 * Best Practices:
 * - Always add new fields as optional (nullable)
 * - Never remove fields (mark as deprecated instead)
 * - Never change field types (add new field instead)
 * - Document breaking changes clearly
 *
 * @see <a href="https://theburningmonk.com/2025/04/event-versioning-strategies-for-event-driven-architectures/">Event Versioning Strategies</a>
 */
interface EventUpcaster<FROM : DomainEvent, TO : DomainEvent> {
    /**
     * Source version that this upcaster handles.
     */
    val fromVersion: Int

    /**
     * Target version that this upcaster produces.
     */
    val toVersion: Int

    /**
     * Event type that this upcaster handles.
     */
    val eventType: String

    /**
     * Upcast an event from old version to new version.
     *
     * @param event The old version event
     * @return The new version event
     */
    fun upcast(event: FROM): TO

    /**
     * Check if this upcaster can handle the given event.
     */
    fun canUpcast(event: DomainEvent): Boolean {
        return event.eventType == eventType && event.version == fromVersion
    }
}

/**
 * Registry for event upcasters.
 *
 * Manages all upcasters and applies them in sequence to transform events
 * from any old version to the latest version.
 *
 * Example:
 * - Event v1 → v2 (add phoneNumber field)
 * - Event v2 → v3 (add registrationSource field)
 * - Registry can upcast v1 → v3 by applying v1→v2 then v2→v3
 *
 * Usage:
 * ```kotlin
 * val registry = EventUpcasterRegistry()
 * registry.register(UserCreatedV1ToV2Upcaster())
 * registry.register(UserCreatedV2ToV3Upcaster())
 *
 * val oldEvent: UserCreatedEventV1 = ...
 * val newEvent: UserCreatedEventV3 = registry.upcast(oldEvent, 3)
 * ```
 */
class EventUpcasterRegistry {
    private val logger = LoggerFactory.getLogger(EventUpcasterRegistry::class.java)
    private val upcasters = mutableMapOf<String, MutableList<EventUpcaster<*, *>>>()

    /**
     * Register an upcaster.
     */
    fun register(upcaster: EventUpcaster<*, *>) {
        upcasters.getOrPut(upcaster.eventType) { mutableListOf() }.add(upcaster)
        logger.info(
            "Registered upcaster for {} from v{} to v{}",
            upcaster.eventType,
            upcaster.fromVersion,
            upcaster.toVersion
        )
    }

    /**
     * Upcast an event to the target version.
     *
     * @param event The event to upcast
     * @param targetVersion The target version
     * @return The upcasted event
     */
    @Suppress("UNCHECKED_CAST")
    fun <T : DomainEvent> upcast(event: DomainEvent, targetVersion: Int): T {
        if (event.version == targetVersion) {
            return event as T
        }

        val eventUpcasters = upcasters[event.eventType]
            ?: throw IllegalArgumentException("No upcasters found for event type: ${event.eventType}")

        var currentEvent: DomainEvent = event

        // Apply upcasters in sequence until we reach target version
        while (currentEvent.version < targetVersion) {
            val upcaster = eventUpcasters.find { it.fromVersion == currentEvent.version }
                ?: throw IllegalArgumentException(
                    "No upcaster found for ${event.eventType} from v${currentEvent.version} to v${currentEvent.version + 1}"
                )

            logger.debug(
                "Upcasting {} from v{} to v{}",
                currentEvent.eventType,
                currentEvent.version,
                upcaster.toVersion
            )

            currentEvent = (upcaster as EventUpcaster<DomainEvent, DomainEvent>).upcast(currentEvent)
        }

        return currentEvent as T
    }

    /**
     * Check if an event can be upcasted to the target version.
     */
    fun canUpcast(event: DomainEvent, targetVersion: Int): Boolean {
        if (event.version == targetVersion) {
            return true
        }

        val eventUpcasters = upcasters[event.eventType] ?: return false

        var currentVersion = event.version
        while (currentVersion < targetVersion) {
            val upcaster = eventUpcasters.find { it.fromVersion == currentVersion }
                ?: return false
            currentVersion = upcaster.toVersion
        }

        return true
    }
}

/**
 * Exception thrown when event upcasting fails.
 */
class EventUpcastingException(
    message: String,
    cause: Throwable? = null
) : RuntimeException(message, cause)
