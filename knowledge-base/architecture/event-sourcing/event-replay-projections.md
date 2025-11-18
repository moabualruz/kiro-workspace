# Event Replay and Projections

## Overview

Event replay is the process of reconstructing state by applying events in order. Projections are read models built from events, optimized for specific query patterns. This guide covers both concepts and implementation strategies.

## Event Replay

### Basic Replay

Event replay reconstructs the current state of an aggregate by applying all events in order:

```kotlin
class Order {
    var id: String = ""
    var customerId: String = ""
    var items: MutableList<OrderItem> = mutableListOf()
    var status: OrderStatus = OrderStatus.PENDING
    var totalAmount: BigDecimal = BigDecimal.ZERO

    fun applyEvent(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> {
                this.id = event.aggregateId
                this.customerId = event.customerId
                this.items = event.items.toMutableList()
                this.totalAmount = event.totalAmount
                this.status = OrderStatus.PLACED
            }
            is OrderItemAdded -> {
                this.items.add(event.item)
                this.totalAmount += event.item.price
            }
            is OrderConfirmed -> {
                this.status = OrderStatus.CONFIRMED
            }
            is OrderShipped -> {
                this.status = OrderStatus.SHIPPED
            }
        }
    }

    companion object {
        fun fromEvents(events: List<DomainEvent>): Order {
            val order = Order()
            events.forEach { order.applyEvent(it) }
            return order
        }
    }
}
```

### Temporal Queries

Query state at a specific point in time:

```kotlin
class EventStore {
    suspend fun getStateAt(aggregateId: String, timestamp: Instant): Order {
        val events = getEventsUntil(aggregateId, timestamp)
        return Order.fromEvents(events)
    }
    
    suspend fun getEventsUntil(aggregateId: String, timestamp: Instant): List<DomainEvent> {
        return dataSource.connection.use { conn ->
            conn.prepareStatement("""
                SELECT event_data FROM events 
                WHERE aggregate_id = ? AND created_at <= ?
                ORDER BY sequence_number ASC
            """).use { stmt ->
                stmt.setObject(1, UUID.fromString(aggregateId))
                stmt.setTimestamp(2, Timestamp.from(timestamp))
                stmt.executeQuery().use { rs ->
                    val events = mutableListOf<DomainEvent>()
                    while (rs.next()) {
                        events.add(Json.decodeFromString(rs.getString(1)))
                    }
                    events
                }
            }
        }
    }
}
```

### Replay with Snapshots

Optimize replay by starting from a snapshot:

```kotlin
class AggregateRepository(private val eventStore: EventStore) {
    suspend fun getAggregate(aggregateId: String): Order {
        // Load latest snapshot
        val snapshot = eventStore.getLatestSnapshot(aggregateId)
        
        val order = if (snapshot != null) {
            snapshot.data as Order
        } else {
            Order()
        }
        
        // Replay events after snapshot
        val events = if (snapshot != null) {
            eventStore.getEventsSince(aggregateId, snapshot.version)
        } else {
            eventStore.getEvents(aggregateId)
        }
        
        events.forEach { order.applyEvent(it) }
        return order
    }
}
```

## Projections

### What are Projections?

Projections are read models built from events. They transform events into optimized data structures for specific queries.

**Benefits:**

- Optimized for read performance
- Denormalized data structure
- Can be rebuilt from events
- Multiple projections for different queries

### Projection Architecture

```
Events → Projection Handler → Read Model (Database)
                            ↓
                        Queries
```

### Simple Projection Example

```kotlin
// Event
data class OrderPlaced(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    override val version: Int = 1,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
) : DomainEvent()

// Read Model
data class OrderSummary(
    val orderId: String,
    val customerId: String,
    val itemCount: Int,
    val totalAmount: BigDecimal,
    val status: String,
    val createdAt: Instant
)

// Projection Handler
class OrderSummaryProjection(private val database: Database) {
    suspend fun handle(event: OrderPlaced) {
        database.execute("""
            INSERT INTO order_summaries (order_id, customer_id, item_count, total_amount, status, created_at)
            VALUES (?, ?, ?, ?, ?, ?)
        """) { stmt ->
            stmt.setString(1, event.aggregateId)
            stmt.setString(2, event.customerId)
            stmt.setInt(3, event.items.size)
            stmt.setBigDecimal(4, event.totalAmount)
            stmt.setString(5, "PLACED")
            stmt.setTimestamp(6, Timestamp.from(event.timestamp))
        }
    }
    
    suspend fun handle(event: OrderShipped) {
        database.execute("""
            UPDATE order_summaries SET status = ? WHERE order_id = ?
        """) { stmt ->
            stmt.setString(1, "SHIPPED")
            stmt.setString(2, event.aggregateId)
        }
    }
}
```

### Projection Handler Pattern

```kotlin
interface ProjectionHandler {
    suspend fun handle(event: DomainEvent)
}

class OrderProjectionHandler(private val database: Database) : ProjectionHandler {
    override suspend fun handle(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> handleOrderPlaced(event)
            is OrderItemAdded -> handleOrderItemAdded(event)
            is OrderConfirmed -> handleOrderConfirmed(event)
            is OrderShipped -> handleOrderShipped(event)
        }
    }
    
    private suspend fun handleOrderPlaced(event: OrderPlaced) {
        database.execute("""
            INSERT INTO orders (id, customer_id, total_amount, status, created_at)
            VALUES (?, ?, ?, ?, ?)
        """) { stmt ->
            stmt.setString(1, event.aggregateId)
            stmt.setString(2, event.customerId)
            stmt.setBigDecimal(3, event.totalAmount)
            stmt.setString(4, "PLACED")
            stmt.setTimestamp(5, Timestamp.from(event.timestamp))
        }
    }
    
    private suspend fun handleOrderItemAdded(event: OrderItemAdded) {
        database.execute("""
            UPDATE orders SET total_amount = total_amount + ? WHERE id = ?
        """) { stmt ->
            stmt.setBigDecimal(1, event.item.price)
            stmt.setString(2, event.aggregateId)
        }
    }
    
    private suspend fun handleOrderConfirmed(event: OrderConfirmed) {
        database.execute("""
            UPDATE orders SET status = ? WHERE id = ?
        """) { stmt ->
            stmt.setString(1, "CONFIRMED")
            stmt.setString(2, event.aggregateId)
        }
    }
    
    private suspend fun handleOrderShipped(event: OrderShipped) {
        database.execute("""
            UPDATE orders SET status = ?, shipped_at = ? WHERE id = ?
        """) { stmt ->
            stmt.setString(1, "SHIPPED")
            stmt.setTimestamp(2, Timestamp.from(Instant.now()))
            stmt.setString(3, event.aggregateId)
        }
    }
}
```

## Projection Manager

### Tracking Projection Progress

```kotlin
data class ProjectionState(
    val projectionName: String,
    val lastProcessedSequence: Long,
    val lastUpdated: Instant
)

class ProjectionManager(
    private val eventStore: EventStore,
    private val handlers: Map<String, ProjectionHandler>
) {
    suspend fun processEvents(projectionName: String) {
        val handler = handlers[projectionName] ?: return
        
        // Get last processed sequence
        val state = eventStore.getProjectionState(projectionName)
        val lastSequence = state?.lastProcessedSequence ?: 0L
        
        // Get new events
        val events = eventStore.getAllEventsSince(lastSequence)
        
        // Process events
        events.forEach { event ->
            handler.handle(event)
        }
        
        // Update projection state
        if (events.isNotEmpty()) {
            val lastEvent = events.last()
            eventStore.updateProjectionState(projectionName, lastEvent.sequence)
        }
    }
}
```

### Continuous Projection Updates

```kotlin
class ProjectionService(
    private val projectionManager: ProjectionManager,
    private val eventStore: EventStore
) {
    private val scope = CoroutineScope(Dispatchers.Default + Job())
    
    fun start() {
        scope.launch {
            while (isActive) {
                try {
                    // Process all projections
                    listOf("order-summary", "customer-orders", "revenue-by-month")
                        .forEach { projectionName ->
                            projectionManager.processEvents(projectionName)
                        }
                    
                    // Wait before next batch
                    delay(1000)
                } catch (e: Exception) {
                    logger.error("Error processing projections", e)
                }
            }
        }
    }
    
    fun stop() {
        scope.cancel()
    }
}
```

## Projection Rebuilding

### Full Rebuild

Rebuild a projection from scratch:

```kotlin
class ProjectionRebuildService(
    private val eventStore: EventStore,
    private val database: Database
) {
    suspend fun rebuildProjection(projectionName: String) {
        // Clear existing projection
        database.execute("DELETE FROM $projectionName")
        
        // Get all events
        val allEvents = eventStore.getAllEventsSince(0)
        
        // Get handler
        val handler = getProjectionHandler(projectionName)
        
        // Process all events
        allEvents.forEach { event ->
            handler.handle(event)
        }
        
        // Update projection state
        if (allEvents.isNotEmpty()) {
            eventStore.updateProjectionState(projectionName, allEvents.last().sequence)
        }
    }
    
    private fun getProjectionHandler(projectionName: String): ProjectionHandler {
        return when (projectionName) {
            "order-summary" -> OrderSummaryProjection(database)
            "customer-orders" -> CustomerOrdersProjection(database)
            else -> throw IllegalArgumentException("Unknown projection: $projectionName")
        }
    }
}
```

### Incremental Rebuild

Rebuild only recent events:

```kotlin
suspend fun rebuildProjectionSince(projectionName: String, sinceSequence: Long) {
    // Get events since sequence
    val events = eventStore.getAllEventsSince(sinceSequence)
    
    // Get handler
    val handler = getProjectionHandler(projectionName)
    
    // Process events
    events.forEach { event ->
        handler.handle(event)
    }
    
    // Update projection state
    if (events.isNotEmpty()) {
        eventStore.updateProjectionState(projectionName, events.last().sequence)
    }
}
```

## Multiple Projections

### Different Views of Same Data

```kotlin
// Projection 1: Order Summary
data class OrderSummary(
    val orderId: String,
    val customerId: String,
    val totalAmount: BigDecimal,
    val status: String
)

// Projection 2: Customer Orders
data class CustomerOrders(
    val customerId: String,
    val orderIds: List<String>,
    val totalSpent: BigDecimal
)

// Projection 3: Revenue by Month
data class RevenueByMonth(
    val month: YearMonth,
    val totalRevenue: BigDecimal,
    val orderCount: Int
)

// Each projection handles events independently
class OrderSummaryProjection(private val db: Database) : ProjectionHandler {
    override suspend fun handle(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> insertOrderSummary(event)
            is OrderShipped -> updateOrderStatus(event)
        }
    }
}

class CustomerOrdersProjection(private val db: Database) : ProjectionHandler {
    override suspend fun handle(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> addOrderToCustomer(event)
            is OrderShipped -> updateCustomerStats(event)
        }
    }
}

class RevenueByMonthProjection(private val db: Database) : ProjectionHandler {
    override suspend fun handle(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> addRevenue(event)
            is OrderShipped -> updateMonthlyStats(event)
        }
    }
}
```

## Projection Queries

### Query Optimized Read Models

```kotlin
class OrderQueryService(private val database: Database) {
    suspend fun getOrderSummary(orderId: String): OrderSummary? {
        return database.query("""
            SELECT order_id, customer_id, total_amount, status 
            FROM order_summaries 
            WHERE order_id = ?
        """) { rs ->
            if (rs.next()) {
                OrderSummary(
                    orderId = rs.getString(1),
                    customerId = rs.getString(2),
                    totalAmount = rs.getBigDecimal(3),
                    status = rs.getString(4)
                )
            } else null
        }
    }
    
    suspend fun getCustomerOrders(customerId: String): List<OrderSummary> {
        return database.query("""
            SELECT order_id, customer_id, total_amount, status 
            FROM order_summaries 
            WHERE customer_id = ?
            ORDER BY created_at DESC
        """) { rs ->
            val orders = mutableListOf<OrderSummary>()
            while (rs.next()) {
                orders.add(OrderSummary(
                    orderId = rs.getString(1),
                    customerId = rs.getString(2),
                    totalAmount = rs.getBigDecimal(3),
                    status = rs.getString(4)
                ))
            }
            orders
        }
    }
    
    suspend fun getRevenueByMonth(month: YearMonth): BigDecimal {
        return database.query("""
            SELECT total_revenue FROM revenue_by_month WHERE month = ?
        """) { rs ->
            if (rs.next()) rs.getBigDecimal(1) else BigDecimal.ZERO
        }
    }
}
```

## Handling Projection Failures

### Error Handling

```kotlin
class ResilientProjectionHandler(
    private val handler: ProjectionHandler,
    private val deadLetterQueue: DeadLetterQueue
) : ProjectionHandler {
    override suspend fun handle(event: DomainEvent) {
        try {
            handler.handle(event)
        } catch (e: Exception) {
            logger.error("Error handling event: ${event.eventId}", e)
            deadLetterQueue.enqueue(event, e)
        }
    }
}

class DeadLetterQueue {
    suspend fun enqueue(event: DomainEvent, error: Exception) {
        database.execute("""
            INSERT INTO dead_letter_queue (event_id, event_data, error_message, created_at)
            VALUES (?, ?, ?, ?)
        """) { stmt ->
            stmt.setString(1, event.eventId)
            stmt.setString(2, Json.encodeToString(event))
            stmt.setString(3, error.message)
            stmt.setTimestamp(4, Timestamp.from(Instant.now()))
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
                // Remove from DLQ
                database.execute("DELETE FROM dead_letter_queue WHERE event_id = ?") { stmt ->
                    stmt.setString(1, event.eventId)
                }
            } catch (e: Exception) {
                // Increment retry count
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

## Projection Monitoring

### Metrics

```kotlin
class ProjectionMetrics(private val meterRegistry: MeterRegistry) {
    fun recordEventProcessed(projectionName: String, duration: Duration) {
        meterRegistry.timer("projection.event.processed", 
            "projection", projectionName).record(duration)
    }
    
    fun recordProjectionLag(projectionName: String, lag: Long) {
        meterRegistry.gauge("projection.lag", 
            "projection", projectionName) { lag.toDouble() }
    }
    
    fun recordProjectionError(projectionName: String) {
        meterRegistry.counter("projection.errors", 
            "projection", projectionName).increment()
    }
}
```

## Next Steps

- Learn about [CQRS Command and Query Separation](cqrs-command-query.md)
- Explore [Snapshot Strategies](snapshot-strategies.md) for performance
- Study [Event Versioning](event-versioning-upcasting.md) for schema evolution
