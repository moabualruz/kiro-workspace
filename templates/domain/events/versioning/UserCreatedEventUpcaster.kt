package {{package}}.domain.events.versioning

import {{package}}.domain.events.examples.UserCreatedEvent
import {{package}}.domain.events.examples.UserCreatedEventV2
import org.springframework.stereotype.Component

/**
 * Example upcaster for UserCreatedEvent from v1 to v2.
 *
 * Changes in v2:
 * - Added phoneNumber field (optional, nullable)
 * - Added registrationSource field (optional, nullable)
 *
 * Migration Strategy:
 * - Set new fields to null (backward compatible)
 * - Preserve all existing fields
 * - Maintain event semantics
 *
 * Usage:
 * ```kotlin
 * val v1Event = UserCreatedEvent(
 *     aggregateId = UUID.randomUUID(),
 *     tenantId = UUID.randomUUID(),
 *     email = "user@example.com",
 *     name = "John Doe",
 *     role = "USER"
 * )
 *
 * val upcaster = UserCreatedV1ToV2Upcaster()
 * val v2Event = upcaster.upcast(v1Event)
 *
 * // v2Event has phoneNumber = null and registrationSource = null
 * ```
 */
@Component
class UserCreatedV1ToV2Upcaster : EventUpcaster<UserCreatedEvent, UserCreatedEventV2> {
    override val fromVersion = 1
    override val toVersion = 2
    override val eventType = "UserCreated"

    override fun upcast(event: UserCreatedEvent): UserCreatedEventV2 {
        return UserCreatedEventV2(
            aggregateId = event.aggregateId,
            tenantId = event.tenantId,
            email = event.email,
            name = event.name,
            role = event.role,
            isEmailVerified = event.isEmailVerified,
            phoneNumber = null, // New field in v2, set to null for backward compatibility
            registrationSource = null, // New field in v2, set to null for backward compatibility
            eventId = event.eventId,
            occurredAt = event.occurredAt
        )
    }
}

/**
 * Example upcaster chain: v1 → v2 → v3
 *
 * Demonstrates how multiple upcasters can be chained together
 * to migrate events across multiple versions.
 *
 * Version History:
 * - v1: email, name, role, isEmailVerified
 * - v2: + phoneNumber, registrationSource
 * - v3: + accountStatus, lastLoginAt
 *
 * Usage:
 * ```kotlin
 * val registry = EventUpcasterRegistry()
 * registry.register(UserCreatedV1ToV2Upcaster())
 * registry.register(UserCreatedV2ToV3Upcaster())
 *
 * val v1Event: UserCreatedEvent = ...
 * val v3Event: UserCreatedEventV3 = registry.upcast(v1Event, 3)
 * ```
 */

/**
 * Example of handling breaking changes with upcasting.
 *
 * Breaking Change Scenario:
 * - v1: role field is String ("USER", "ADMIN")
 * - v2: role field is enum Role (USER, ADMIN, MODERATOR)
 *
 * Migration Strategy:
 * - Parse string role to enum
 * - Handle unknown roles gracefully (default to USER)
 * - Log warnings for unmapped roles
 *
 * ```kotlin
 * @Component
 * class UserCreatedV1ToV2BreakingChangeUpcaster : EventUpcaster<UserCreatedEventV1, UserCreatedEventV2> {
 *     override val fromVersion = 1
 *     override val toVersion = 2
 *     override val eventType = "UserCreated"
 *
 *     override fun upcast(event: UserCreatedEventV1): UserCreatedEventV2 {
 *         val role = try {
 *             Role.valueOf(event.role.uppercase())
 *         } catch (e: IllegalArgumentException) {
 *             logger.warn("Unknown role '{}' in event {}, defaulting to USER", event.role, event.eventId)
 *             Role.USER
 *         }
 *
 *         return UserCreatedEventV2(
 *             aggregateId = event.aggregateId,
 *             tenantId = event.tenantId,
 *             email = event.email,
 *             name = event.name,
 *             role = role, // Converted from String to enum
 *             isEmailVerified = event.isEmailVerified,
 *             eventId = event.eventId,
 *             occurredAt = event.occurredAt
 *         )
 *     }
 * }
 * ```
 */

/**
 * Best Practices for Event Versioning:
 *
 * 1. Additive Changes (Backward Compatible):
 *    - Add new optional fields (nullable)
 *    - Add new event types
 *    - Add new enum values
 *    ✅ Safe, no upcasting needed
 *
 * 2. Non-Breaking Changes:
 *    - Rename fields (keep old field, mark deprecated)
 *    - Change field types (add new field, keep old)
 *    ⚠️ Requires upcasting, but safe
 *
 * 3. Breaking Changes (Avoid if possible):
 *    - Remove fields
 *    - Change field types without keeping old
 *    - Change field semantics
 *    ❌ Requires careful migration, can break consumers
 *
 * 4. Schema Evolution Checklist:
 *    - [ ] Document changes in CHANGELOG
 *    - [ ] Increment version number
 *    - [ ] Create upcaster if needed
 *    - [ ] Test upcaster with real data
 *    - [ ] Update consumers to handle new version
 *    - [ ] Deploy upcaster before publishing new events
 *    - [ ] Monitor for upcasting errors
 *
 * 5. Deprecation Process:
 *    - Mark old fields as @Deprecated
 *    - Document migration path
 *    - Keep old fields for at least 6 months
 *    - Remove old fields only after all consumers upgraded
 */
