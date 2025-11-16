# Event Versioning and Upcasting

## Overview

As your domain evolves, event schemas change. Event versioning and upcasting are strategies for handling schema evolution without breaking existing events. This guide covers versioning patterns and upcasting implementations.

## Why Event Versioning?

### Problem: Schema Evolution

Events are immutable and stored forever. When your domain changes, you need to handle old events:

```
v1: OrderPlaced { orderId, customerId, items, totalAmount }
v2: OrderPlaced { orderId, customerId, items, totalAmount, discountCode }
v3: OrderPlaced { orderId, customerId, items, totalAmount, discountCode, shippingMethod }
```

### Solutions

1. **Versioned Events**: Create new event types for new versions
2. **Upcasting**: Transform old events to new format on read
3. **Downcasting**: Transform new events to old format for compatibility

## Event Versioning Strategies

### 1. Explicit Versioning

Include version in event type name:

```kotlin
// Version 1
data class OrderPlacedV1(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
) : DomainEvent()

// Version 2
data class OrderPlacedV2(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val discountCode: String?
) : DomainEvent()

// Version 3
data class OrderPlacedV3(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val discountCode: String?,
    val shippingMethod: ShippingMethod
) : DomainEvent()
```

### 2. Semantic Versioning

Use semantic versioning for events:

```kotlin
@Serializable
data class OrderPlaced(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    val version: String = "1.0.0",  // Semantic version
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val discountCode: String? = null,
    val shippingMethod: ShippingMethod? = null
) : DomainEvent()
```

### 3. Schema Registry

Use a schema registry to manage versions:

```kotlin
class SchemaRegistry {
    private val schemas = mapOf(
        "OrderPlaced:1" to """
            {
                "type": "object",
                "properties": {
                    "orderId": {"type": "string"},
                    "customerId": {"type": "string"},
                    "items": {"type": "array"},
                    "totalAmount": {"type": "number"}
                }
            }
        """,
        "OrderPlaced:2" to """
            {
                "type": "object",
                "properties": {
                    "orderId": {"type": "string"},
                    "customerId": {"type": "string"},
                    "items": {"type": "array"},
                    "totalAmount": {"type": "number"},
                    "discountCode": {"type": "string"}
                }
            }
        """
    )
    
    fun getSchema(eventType: String, version: Int): String? {
        return schemas["$eventType:$version"]
    }
}
```

## Upcasting

Upcasting transforms old events to new format on read:

### Basic Upcasting

```kotlin
interface EventUpcaster {
    fun canUpcast(eventType: String, version: Int): Boolean
    fun upcast(eventData: String): String
}

class OrderPlacedUpcasterV1ToV2 : EventUpcaster {
    override fun canUpcast(eventType: String, version: Int): Boolean {
        return eventType == "OrderPlaced" && version == 1
    }
    
    override fun upcast(eventData: String): String {
        val v1Event = Json.decodeFromString<OrderPlacedV1>(eventData)
        
        val v2Event = OrderPlacedV2(
            aggregateId = v1Event.aggregateId,
            eventId = v1Event.eventId,
            timestamp = v1Event.timestamp,
            customerId = v1Event.customerId,
            items = v1Event.items,
            totalAmount = v1Event.totalAmount,
            discountCode = null  // Default for new field
        )
        
        return Json.encodeToString(v2Event)
    }
}

class OrderPlacedUpcasterV2ToV3 : EventUpcaster {
    override fun canUpcast(eventType: String, version: Int): Boolean {
        return eventType == "OrderPlaced" && version == 2
    }
    
    override fun upcast(eventData: String): String {
        val v2Event = Json.decodeFromString<OrderPlacedV2>(eventData)
        
        val v3Event = OrderPlacedV3(
            aggregateId = v2Event.aggregateId,
            eventId = v2Event.eventId,
            timestamp = v2Event.timestamp,
            customerId = v2Event.customerId,
            items = v2Event.items,
            totalAmount = v2Event.totalAmount,
            discountCode = v2Event.discountCode,
            shippingMethod = ShippingMethod.STANDARD  // Default for new field
        )
        
        return Json.encodeToString(v3Event)
    }
}
```

### Upcasting Chain

```kotlin
class UpcasterChain(private val upcasters: List<EventUpcaster>) {
    fun upcast(eventType: String, version: Int, eventData: String): String {
        var currentData = eventData
        var currentVersion = version
        
        while (currentVersion < CURRENT_VERSION) {
            val upcaster = upcasters.find { 
                it.canUpcast(eventType, currentVersion) 
            } ?: break
            
            currentData = upcaster.upcast(currentData)
            currentVersion++
        }
        
        return currentData
    }
    
    companion object {
        const val CURRENT_VERSION = 3
    }
}

// Usage
val chain = UpcasterChain(listOf(
    OrderPlacedUpcasterV1ToV2(),
    OrderPlacedUpcasterV2ToV3()
))

val upcastedEvent = chain.upcast("OrderPlaced", 1, oldEventJson)
```

### Automatic Upcasting in Event Store

```kotlin
class UpcasterEventStore(
    private val eventStore: EventStore,
    private val upcasterChain: UpcasterChain
) : EventStore {
    override suspend fun getEvents(aggregateId: String): List<DomainEvent> {
        val rawEvents = eventStore.getEvents(aggregateId)
        
        return rawEvents.map { event ->
            val eventType = event::class.simpleName ?: return@map event
            val version = event.version
            
            val upcastedJson = upcasterChain.upcast(
                eventType,
                version,
                Json.encodeToString(event)
            )
            
            Json.decodeFromString<DomainEvent>(upcastedJson)
        }
    }
}
```

## Schema Evolution Patterns

### 1. Adding Optional Fields

Add new optional fields with defaults:

```kotlin
// Before
data class OrderPlacedV1(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
)

// After
data class OrderPlacedV2(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val discountCode: String? = null  // Optional with default
)

// Upcaster
class AddDiscountCodeUpcaster : EventUpcaster {
    override fun upcast(eventData: String): String {
        val v1 = Json.decodeFromString<OrderPlacedV1>(eventData)
        val v2 = OrderPlacedV2(
            orderId = v1.orderId,
            customerId = v1.customerId,
            items = v1.items,
            totalAmount = v1.totalAmount,
            discountCode = null
        )
        return Json.encodeToString(v2)
    }
}
```

### 2. Adding Required Fields

Add required fields with computed defaults:

```kotlin
// Before
data class OrderPlacedV1(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
)

// After
data class OrderPlacedV2(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val shippingMethod: ShippingMethod  // Required
)

// Upcaster with computed default
class AddShippingMethodUpcaster : EventUpcaster {
    override fun upcast(eventData: String): String {
        val v1 = Json.decodeFromString<OrderPlacedV1>(eventData)
        val v2 = OrderPlacedV2(
            orderId = v1.orderId,
            customerId = v1.customerId,
            items = v1.items,
            totalAmount = v1.totalAmount,
            shippingMethod = ShippingMethod.STANDARD  // Computed default
        )
        return Json.encodeToString(v2)
    }
}
```

### 3. Renaming Fields

Rename fields while maintaining compatibility:

```kotlin
// Before
data class OrderPlacedV1(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
)

// After
data class OrderPlacedV2(
    val id: String,  // Renamed from orderId
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
)

// Upcaster
class RenameOrderIdUpcaster : EventUpcaster {
    override fun upcast(eventData: String): String {
        val v1 = Json.decodeFromString<OrderPlacedV1>(eventData)
        val v2 = OrderPlacedV2(
            id = v1.orderId,  // Map old field to new
            customerId = v1.customerId,
            items = v1.items,
            totalAmount = v1.totalAmount
        )
        return Json.encodeToString(v2)
    }
}
```

### 4. Splitting Events

Split one event into multiple events:

```kotlin
// Before
data class OrderPlacedV1(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val shippingAddress: Address,
    val billingAddress: Address
)

// After (split into two events)
data class OrderPlacedV2(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
)

data class ShippingAddressSetV1(
    val orderId: String,
    val shippingAddress: Address,
    val billingAddress: Address
)

// Upcaster
class SplitOrderPlacedUpcaster : EventUpcaster {
    override fun upcast(eventData: String): List<String> {
        val v1 = Json.decodeFromString<OrderPlacedV1>(eventData)
        
        val orderPlaced = OrderPlacedV2(
            orderId = v1.orderId,
            customerId = v1.customerId,
            items = v1.items,
            totalAmount = v1.totalAmount
        )
        
        val addressSet = ShippingAddressSetV1(
            orderId = v1.orderId,
            shippingAddress = v1.shippingAddress,
            billingAddress = v1.billingAddress
        )
        
        return listOf(
            Json.encodeToString(orderPlaced),
            Json.encodeToString(addressSet)
        )
    }
}
```

### 5. Merging Events

Merge multiple events into one:

```kotlin
// Before (two events)
data class OrderPlacedV1(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
)

data class ShippingAddressSetV1(
    val orderId: String,
    val shippingAddress: Address
)

// After (merged)
data class OrderPlacedV2(
    val orderId: String,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val shippingAddress: Address
)

// Upcaster (requires context of multiple events)
class MergeOrderEventsUpcaster : EventUpcaster {
    override fun upcast(events: List<String>): String {
        val orderPlaced = Json.decodeFromString<OrderPlacedV1>(events[0])
        val addressSet = Json.decodeFromString<ShippingAddressSetV1>(events[1])
        
        val merged = OrderPlacedV2(
            orderId = orderPlaced.orderId,
            customerId = orderPlaced.customerId,
            items = orderPlaced.items,
            totalAmount = orderPlaced.totalAmount,
            shippingAddress = addressSet.shippingAddress
        )
        
        return Json.encodeToString(merged)
    }
}
```

## Downcasting

Transform new events to old format for backward compatibility:

```kotlin
interface EventDowncaster {
    fun canDowncast(eventType: String, version: Int): Boolean
    fun downcast(eventData: String): String
}

class OrderPlacedDowncasterV3ToV2 : EventDowncaster {
    override fun canDowncast(eventType: String, version: Int): Boolean {
        return eventType == "OrderPlaced" && version == 3
    }
    
    override fun downcast(eventData: String): String {
        val v3Event = Json.decodeFromString<OrderPlacedV3>(eventData)
        
        val v2Event = OrderPlacedV2(
            aggregateId = v3Event.aggregateId,
            eventId = v3Event.eventId,
            timestamp = v3Event.timestamp,
            customerId = v3Event.customerId,
            items = v3Event.items,
            totalAmount = v3Event.totalAmount,
            discountCode = v3Event.discountCode
            // Drop shippingMethod
        )
        
        return Json.encodeToString(v2Event)
    }
}
```

## Event Versioning Best Practices

### 1. Version from the Start

```kotlin
@Serializable
data class OrderPlaced(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    val version: Int = 1,  // Always include version
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
) : DomainEvent()
```

### 2. Document Schema Changes

```kotlin
/**
 * OrderPlaced Event Versions
 * 
 * v1: Initial version
 *   - orderId, customerId, items, totalAmount
 * 
 * v2: Added discount support
 *   - Added: discountCode (optional)
 *   - Upcaster: OrderPlacedUpcasterV1ToV2
 * 
 * v3: Added shipping method
 *   - Added: shippingMethod (required, defaults to STANDARD)
 *   - Upcaster: OrderPlacedUpcasterV2ToV3
 */
```

### 3. Test Upcasting

```kotlin
class OrderPlacedUpcasterTests {
    @Test
    fun testUpcasterV1ToV2() {
        val v1Event = OrderPlacedV1(...)
        val v1Json = Json.encodeToString(v1Event)
        
        val upcaster = OrderPlacedUpcasterV1ToV2()
        val v2Json = upcaster.upcast(v1Json)
        
        val v2Event = Json.decodeFromString<OrderPlacedV2>(v2Json)
        
        assertEquals(v1Event.orderId, v2Event.orderId)
        assertEquals(v1Event.customerId, v2Event.customerId)
        assertNull(v2Event.discountCode)
    }
}
```

### 4. Gradual Migration

Migrate events gradually:

```kotlin
class EventMigrationService(
    private val eventStore: EventStore,
    private val upcasterChain: UpcasterChain
) {
    suspend fun migrateEventsGradually(batchSize: Int = 1000) {
        var offset = 0
        
        while (true) {
            val events = eventStore.getEventsWithOffset(offset, batchSize)
            if (events.isEmpty()) break
            
            events.forEach { event ->
                val upcastedJson = upcasterChain.upcast(
                    event::class.simpleName ?: return@forEach,
                    event.version,
                    Json.encodeToString(event)
                )
                
                // Store migrated event
                eventStore.updateEvent(event.eventId, upcastedJson)
            }
            
            offset += batchSize
        }
    }
}
```

## Monitoring Event Versions

```kotlin
class EventVersionMetrics(private val meterRegistry: MeterRegistry) {
    fun recordEventVersion(eventType: String, version: Int) {
        meterRegistry.counter("events.by_version", 
            "type", eventType,
            "version", version.toString()
        ).increment()
    }
    
    fun recordUpcasting(eventType: String, fromVersion: Int, toVersion: Int) {
        meterRegistry.counter("events.upcasted",
            "type", eventType,
            "from", fromVersion.toString(),
            "to", toVersion.toString()
        ).increment()
    }
}
```

## Next Steps

- Learn about [Saga Patterns](saga-patterns.md) for distributed transactions
- Explore [Snapshot Strategies](snapshot-strategies.md) for performance
- Study [Event Store Design](event-store-design.md) for implementation details
