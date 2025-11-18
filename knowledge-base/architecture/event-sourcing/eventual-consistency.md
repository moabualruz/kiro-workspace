# Eventual Consistency

## Overview

Eventual consistency is a consistency model where updates to a distributed system are not immediately visible to all nodes, but will eventually become consistent. This guide covers strategies for handling eventual consistency in event-sourced and CQRS systems.

## Consistency Models

### Strong Consistency

All nodes see the same data at the same time:

```
Write → Immediate visibility to all reads
```

**Pros:**

- Simple to reason about
- No stale data

**Cons:**

- Requires synchronous coordination
- Limits scalability
- Higher latency

### Eventual Consistency

Updates propagate asynchronously:

```
Write → Event → Async Propagation → Read Model Update
```

**Pros:**

- Better scalability
- Higher availability
- Lower latency for writes

**Cons:**

- Temporary inconsistency
- More complex to reason about
- Requires handling stale data

## Eventual Consistency in Event Sourcing

### Write-Read Consistency

```
1. Command Handler writes event to Event Store
2. Event is published
3. Projections update asynchronously
4. Query reads from projection
```

```kotlin
// Step 1: Write event
val event = OrderPlaced(...)
eventStore.append(orderId, listOf(event))

// Step 2: Publish event
eventPublisher.publish(event)

// Step 3: Projection updates (async)
// There's a delay here

// Step 4: Query reads from projection
val order = queryService.getOrder(orderId)
// May not see the order immediately
```

### Handling Stale Reads

```kotlin
class OrderQueryService(
    private val database: Database,
    private val eventStore: EventStore
) {
    suspend fun getOrderWithFallback(orderId: String): OrderSummary? {
        // Try to get from projection (read model)
        val projection = database.query("""
            SELECT * FROM order_summaries WHERE order_id = ?
        """)
        
        if (projection != null) {
            return projection
        }
        
        // Fallback: reconstruct from events
        val events = eventStore.getEvents(orderId)
        if (events.isNotEmpty()) {
            val order = Order.fromEvents(events)
            return OrderSummary.from(order)
        }
        
        return null
    }
}
```

## Handling Eventual Consistency

### 1. Accept Temporary Inconsistency

Design systems that tolerate temporary stale data:

```kotlin
// User creates order
val orderId = commandBus.execute(PlaceOrderCommand(...))

// Immediately redirect to order page
// Order may not be visible yet (projection still updating)
// Show loading state or "Order is being processed"
```

### 2. Polling for Consistency

Poll until data is consistent:

```kotlin
suspend fun waitForOrderCreation(orderId: String, maxWaitMs: Long = 5000): OrderSummary? {
    val startTime = System.currentTimeMillis()
    
    while (System.currentTimeMillis() - startTime < maxWaitMs) {
        val order = queryService.getOrder(orderId)
        if (order != null) {
            return order
        }
        delay(100)
    }
    
    return null
}

// Usage
val orderId = commandBus.execute(PlaceOrderCommand(...))
val order = waitForOrderCreation(orderId)
```

### 3. Event-Based Notifications

Notify clients when data becomes consistent:

```kotlin
// Server-Sent Events (SSE)
@GetMapping("/orders/{orderId}/wait")
suspend fun waitForOrder(
    @PathVariable orderId: String,
    response: HttpServletResponse
): SseEmitter {
    val emitter = SseEmitter()
    
    launch {
        var attempts = 0
        while (attempts < 50) {
            val order = queryService.getOrder(orderId)
            if (order != null) {
                emitter.send(SseEmitter.event()
                    .id(UUID.randomUUID().toString())
                    .name("order-ready")
                    .data(order)
                    .build())
                emitter.complete()
                return@launch
            }
            delay(100)
            attempts++
        }
        
        emitter.completeWithError(Exception("Order not found"))
    }
    
    return emitter
}

// Client
const eventSource = new EventSource(`/api/orders/${orderId}/wait`);
eventSource.addEventListener('order-ready', (event) => {
    const order = JSON.parse(event.data);
    console.log('Order ready:', order);
    eventSource.close();
});
```

### 4. Idempotent Operations

Make operations idempotent to handle retries safely:

```kotlin
data class PlaceOrderCommand(
    val idempotencyKey: String,  // Unique key for this operation
    val customerId: String,
    val items: List<OrderItem>
)

class PlaceOrderCommandHandler(
    private val orderRepository: OrderRepository,
    private val eventStore: EventStore
) {
    suspend fun handle(command: PlaceOrderCommand): Result<String> {
        // Check if we've already processed this command
        val existingOrder = orderRepository.findByIdempotencyKey(command.idempotencyKey)
        if (existingOrder != null) {
            return Result.success(existingOrder.id)
        }
        
        // Process command
        val order = Order.create(
            customerId = command.customerId,
            items = command.items,
            idempotencyKey = command.idempotencyKey
        )
        
        orderRepository.save(order)
        return Result.success(order.id)
    }
}
```

### 5. Correlation IDs

Track requests through the system:

```kotlin
data class PlaceOrderCommand(
    val correlationId: String,  // Trace through system
    val customerId: String,
    val items: List<OrderItem>
)

class OrderEventHandler(
    private val projectionHandlers: List<ProjectionHandler>
) {
    suspend fun handle(event: DomainEvent, correlationId: String) {
        projectionHandlers.forEach { handler ->
            try {
                handler.handle(event)
                logger.info("Event processed", mapOf(
                    "correlationId" to correlationId,
                    "eventId" to event.eventId,
                    "handler" to handler::class.simpleName
                ))
            } catch (e: Exception) {
                logger.error("Error processing event", mapOf(
                    "correlationId" to correlationId,
                    "eventId" to event.eventId,
                    "handler" to handler::class.simpleName,
                    "error" to e.message
                ))
            }
        }
    }
}
```

## Consistency Guarantees

### Read-Your-Own-Writes

Ensure users see their own writes immediately:

```kotlin
class UserSessionOrderService(
    private val queryService: OrderQueryService,
    private val eventStore: EventStore,
    private val userSession: UserSession
) {
    suspend fun getOrder(orderId: String): OrderSummary? {
        // Check if user just created this order
        val recentEvents = userSession.getRecentEvents()
        val userCreatedOrder = recentEvents.any { event ->
            event is OrderPlaced && event.aggregateId == orderId
        }
        
        if (userCreatedOrder) {
            // Reconstruct from events (guaranteed to be up-to-date)
            val events = eventStore.getEvents(orderId)
            return OrderSummary.from(Order.fromEvents(events))
        }
        
        // Otherwise, use projection (may be stale)
        return queryService.getOrder(orderId)
    }
}
```

### Monotonic Reads

Ensure reads don't go backwards in time:

```kotlin
class MonotonicReadOrderService(
    private val queryService: OrderQueryService,
    private val cache: Cache<String, OrderSummary>
) {
    suspend fun getOrder(orderId: String): OrderSummary? {
        // Check cache first
        val cached = cache.get(orderId)
        if (cached != null) {
            return cached
        }
        
        // Get from query service
        val order = queryService.getOrder(orderId)
        if (order != null) {
            cache.put(orderId, order)
        }
        
        return order
    }
}
```

## Handling Projection Failures

### Retry Logic

```kotlin
class ResilientProjectionHandler(
    private val handler: ProjectionHandler,
    private val retryPolicy: RetryPolicy
) : ProjectionHandler {
    override suspend fun handle(event: DomainEvent) {
        retryPolicy.execute {
            handler.handle(event)
        }
    }
}

class ExponentialBackoffRetryPolicy(
    private val maxRetries: Int = 3,
    private val initialDelayMs: Long = 100
) : RetryPolicy {
    override suspend fun execute(block: suspend () -> Unit) {
        var delay = initialDelayMs
        var lastException: Exception? = null
        
        repeat(maxRetries) { attempt ->
            try {
                block()
                return
            } catch (e: Exception) {
                lastException = e
                if (attempt < maxRetries - 1) {
                    delay(delay)
                    delay *= 2
                }
            }
        }
        
        throw lastException ?: Exception("Max retries exceeded")
    }
}
```

### Dead Letter Queue

```kotlin
class DeadLetterQueueProjectionHandler(
    private val handler: ProjectionHandler,
    private val dlq: DeadLetterQueue
) : ProjectionHandler {
    override suspend fun handle(event: DomainEvent) {
        try {
            handler.handle(event)
        } catch (e: Exception) {
            logger.error("Error handling event, moving to DLQ", e)
            dlq.enqueue(event, e)
        }
    }
}

class DeadLetterQueue(private val database: Database) {
    suspend fun enqueue(event: DomainEvent, error: Exception) {
        database.execute("""
            INSERT INTO dead_letter_queue (event_id, event_data, error_message, retry_count)
            VALUES (?, ?, ?, 0)
        """) { stmt ->
            stmt.setString(1, event.eventId)
            stmt.setString(2, Json.encodeToString(event))
            stmt.setString(3, error.message)
        }
    }
    
    suspend fun retry() {
        val events = database.query("""
            SELECT event_data FROM dead_letter_queue 
            WHERE retry_count < 3
            ORDER BY created_at ASC
            LIMIT 100
        """) { rs ->
            val events = mutableListOf<DomainEvent>()
            while (rs.next()) {
                events.add(Json.decodeFromString(rs.getString(1)))
            }
            events
        }
        
        events.forEach { event ->
            try {
                handler.handle(event)
                database.execute("DELETE FROM dead_letter_queue WHERE event_id = ?") { stmt ->
                    stmt.setString(1, event.eventId)
                }
            } catch (e: Exception) {
                database.execute("""
                    UPDATE dead_letter_queue SET retry_count = retry_count + 1 
                    WHERE event_id = ?
                """) { stmt ->
                    stmt.setString(1, event.eventId)
                }
            }
        }
    }
}
```

## Monitoring Consistency

### Projection Lag

```kotlin
class ProjectionLagMonitor(
    private val eventStore: EventStore,
    private val database: Database,
    private val meterRegistry: MeterRegistry
) {
    suspend fun monitorLag() {
        while (true) {
            // Get latest event sequence
            val latestSequence = eventStore.getLatestSequence()
            
            // Get projection states
            val projections = listOf("order-summary", "customer-orders", "revenue")
            
            projections.forEach { projectionName ->
                val projectionState = database.query("""
                    SELECT last_processed_sequence FROM projection_state 
                    WHERE projection_name = ?
                """) { rs ->
                    if (rs.next()) rs.getLong(1) else 0L
                }
                
                val lag = latestSequence - projectionState
                meterRegistry.gauge("projection.lag", 
                    "projection", projectionName) { lag.toDouble() }
            }
            
            delay(5000)  // Check every 5 seconds
        }
    }
}
```

### Consistency Alerts

```kotlin
class ConsistencyAlertService(
    private val lagMonitor: ProjectionLagMonitor,
    private val alertService: AlertService
) {
    suspend fun monitorConsistency() {
        while (true) {
            val lag = lagMonitor.getCurrentLag()
            
            if (lag > 10000) {  // More than 10,000 events behind
                alertService.alert(
                    severity = AlertSeverity.WARNING,
                    message = "Projection lag is high: $lag events",
                    details = mapOf(
                        "lag" to lag,
                        "timestamp" to Instant.now()
                    )
                )
            }
            
            delay(10000)  // Check every 10 seconds
        }
    }
}
```

## Best Practices

1. **Accept Eventual Consistency**: Design systems that tolerate temporary inconsistency
2. **Use Idempotent Operations**: Make operations safe to retry
3. **Implement Correlation IDs**: Track requests through the system
4. **Monitor Projection Lag**: Alert when projections fall behind
5. **Provide Fallbacks**: Have strategies for stale data
6. **Use Polling or Events**: Notify clients when data becomes consistent
7. **Test Consistency**: Include eventual consistency in tests

## Next Steps

- Learn about [Snapshot Strategies](snapshot-strategies.md)
- Explore [Event Versioning](event-versioning-upcasting.md)
- Study [Saga Patterns](saga-patterns.md) for distributed transactions
