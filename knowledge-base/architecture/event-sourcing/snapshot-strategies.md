# Snapshot Strategies

## Overview

Snapshots are performance optimizations that store the state of an aggregate at a point in time. Instead of replaying all events from the beginning, you can load a snapshot and replay only recent events. This guide covers snapshot strategies and implementation patterns.

## Why Snapshots?

### Problem: Long Event Streams

As aggregates accumulate events, replaying all events becomes slow:

```
Order with 10,000 events:
- Replay all 10,000 events: 500ms
- Replay from snapshot (event 9,000): 50ms
- 10x performance improvement
```

### When to Use Snapshots

Use snapshots when:

- Aggregates have long event histories (100+ events)
- Replay performance is critical
- You have high read volume
- Aggregate state is complex

### When NOT to Use Snapshots

Avoid snapshots for:

- Aggregates with few events (< 50)
- Write-heavy workloads
- Simple state reconstruction
- When consistency is critical

## Snapshot Design

### Snapshot Schema

```sql
CREATE TABLE snapshots (
    snapshot_id UUID PRIMARY KEY,
    aggregate_id UUID NOT NULL,
    aggregate_type VARCHAR(255) NOT NULL,
    aggregate_version INT NOT NULL,
    snapshot_data JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL,
    UNIQUE(aggregate_id, aggregate_type)
);

CREATE INDEX idx_snapshots_aggregate_id ON snapshots(aggregate_id);
```

### Snapshot Data Structure

```kotlin
data class Snapshot(
    val snapshotId: String,
    val aggregateId: String,
    val aggregateType: String,
    val aggregateVersion: Int,
    val snapshotData: String,  // Serialized aggregate state
    val createdAt: Instant
)
```

## Snapshot Strategies

### 1. Time-Based Snapshots

Create snapshots at regular time intervals:

```kotlin
class TimeBasedSnapshotStrategy(
    private val intervalMinutes: Int = 60
) : SnapshotStrategy {
    override suspend fun shouldCreateSnapshot(
        aggregate: Order,
        lastSnapshot: Snapshot?
    ): Boolean {
        if (lastSnapshot == null) return true
        
        val timeSinceSnapshot = Duration.between(
            lastSnapshot.createdAt,
            Instant.now()
        )
        
        return timeSinceSnapshot.toMinutes() >= intervalMinutes
    }
}

// Usage
val strategy = TimeBasedSnapshotStrategy(intervalMinutes = 60)

if (strategy.shouldCreateSnapshot(order, lastSnapshot)) {
    eventStore.saveSnapshot(Snapshot(
        aggregateId = order.id,
        aggregateType = "Order",
        aggregateVersion = order.version,
        snapshotData = Json.encodeToString(order)
    ))
}
```

### 2. Event-Count-Based Snapshots

Create snapshots after a certain number of events:

```kotlin
class EventCountSnapshotStrategy(
    private val eventThreshold: Int = 100
) : SnapshotStrategy {
    override suspend fun shouldCreateSnapshot(
        aggregate: Order,
        lastSnapshot: Snapshot?
    ): Boolean {
        val lastVersion = lastSnapshot?.aggregateVersion ?: 0
        val eventsSinceSnapshot = aggregate.version - lastVersion
        
        return eventsSinceSnapshot >= eventThreshold
    }
}

// Usage
val strategy = EventCountSnapshotStrategy(eventThreshold = 100)

if (strategy.shouldCreateSnapshot(order, lastSnapshot)) {
    eventStore.saveSnapshot(...)
}
```

### 3. Hybrid Strategy

Combine multiple conditions:

```kotlin
class HybridSnapshotStrategy(
    private val eventThreshold: Int = 100,
    private val timeIntervalMinutes: Int = 60
) : SnapshotStrategy {
    override suspend fun shouldCreateSnapshot(
        aggregate: Order,
        lastSnapshot: Snapshot?
    ): Boolean {
        if (lastSnapshot == null) return true
        
        // Check event count
        val lastVersion = lastSnapshot.aggregateVersion
        val eventsSinceSnapshot = aggregate.version - lastVersion
        if (eventsSinceSnapshot >= eventThreshold) return true
        
        // Check time interval
        val timeSinceSnapshot = Duration.between(
            lastSnapshot.createdAt,
            Instant.now()
        )
        if (timeSinceSnapshot.toMinutes() >= timeIntervalMinutes) return true
        
        return false
    }
}
```

### 4. Adaptive Strategy

Adjust snapshot frequency based on aggregate characteristics:

```kotlin
class AdaptiveSnapshotStrategy : SnapshotStrategy {
    override suspend fun shouldCreateSnapshot(
        aggregate: Order,
        lastSnapshot: Snapshot?
    ): Boolean {
        if (lastSnapshot == null) return true
        
        // High-value orders: snapshot more frequently
        if (aggregate.totalAmount > BigDecimal("10000")) {
            return aggregate.version - lastSnapshot.aggregateVersion >= 50
        }
        
        // Regular orders: snapshot less frequently
        return aggregate.version - lastSnapshot.aggregateVersion >= 200
    }
}
```

## Snapshot Implementation

### Basic Snapshot Repository

```kotlin
class SnapshotRepository(private val eventStore: EventStore) {
    suspend fun getAggregateWithSnapshot(aggregateId: String): Order {
        // Load latest snapshot
        val snapshot = eventStore.getLatestSnapshot(aggregateId)
        
        val order = if (snapshot != null) {
            // Deserialize snapshot
            Json.decodeFromString<Order>(snapshot.snapshotData)
        } else {
            Order()
        }
        
        // Replay events after snapshot
        val events = if (snapshot != null) {
            eventStore.getEventsSince(aggregateId, snapshot.aggregateVersion)
        } else {
            eventStore.getEvents(aggregateId)
        }
        
        events.forEach { order.applyEvent(it) }
        return order
    }
    
    suspend fun saveWithSnapshot(
        aggregate: Order,
        events: List<DomainEvent>,
        strategy: SnapshotStrategy
    ) {
        // Save events
        eventStore.append(aggregate.id, events)
        
        // Check if snapshot should be created
        val lastSnapshot = eventStore.getLatestSnapshot(aggregate.id)
        if (strategy.shouldCreateSnapshot(aggregate, lastSnapshot)) {
            eventStore.saveSnapshot(Snapshot(
                aggregateId = aggregate.id,
                aggregateType = "Order",
                aggregateVersion = aggregate.version,
                snapshotData = Json.encodeToString(aggregate)
            ))
        }
    }
}
```

### Snapshot Versioning

Handle snapshot schema changes:

```kotlin
@Serializable
data class OrderSnapshot(
    val version: Int = 1,  // Snapshot schema version
    val id: String,
    val customerId: String,
    val items: List<OrderItem>,
    val status: OrderStatus,
    val totalAmount: BigDecimal
)

class SnapshotDeserializer {
    fun deserialize(snapshotData: String): Order {
        val snapshot = Json.decodeFromString<OrderSnapshot>(snapshotData)
        
        return when (snapshot.version) {
            1 -> deserializeV1(snapshot)
            2 -> deserializeV2(snapshot)
            else -> throw IllegalArgumentException("Unknown snapshot version: ${snapshot.version}")
        }
    }
    
    private fun deserializeV1(snapshot: OrderSnapshot): Order {
        // Handle version 1 schema
        return Order().apply {
            id = snapshot.id
            customerId = snapshot.customerId
            items = snapshot.items.toMutableList()
            status = snapshot.status
            totalAmount = snapshot.totalAmount
        }
    }
    
    private fun deserializeV2(snapshot: OrderSnapshot): Order {
        // Handle version 2 schema (with additional fields)
        return Order().apply {
            id = snapshot.id
            customerId = snapshot.customerId
            items = snapshot.items.toMutableList()
            status = snapshot.status
            totalAmount = snapshot.totalAmount
            // Handle new fields
        }
    }
}
```

## Snapshot Consistency

### Ensuring Consistency

```kotlin
class ConsistentSnapshotRepository(
    private val eventStore: EventStore,
    private val snapshotStrategy: SnapshotStrategy
) {
    suspend fun getAggregate(aggregateId: String): Order {
        return withContext(Dispatchers.IO) {
            // Load snapshot and events atomically
            val snapshot = eventStore.getLatestSnapshot(aggregateId)
            val events = if (snapshot != null) {
                eventStore.getEventsSince(aggregateId, snapshot.aggregateVersion)
            } else {
                eventStore.getEvents(aggregateId)
            }
            
            // Reconstruct state
            val order = if (snapshot != null) {
                Json.decodeFromString<Order>(snapshot.snapshotData)
            } else {
                Order()
            }
            
            events.forEach { order.applyEvent(it) }
            order
        }
    }
    
    suspend fun save(aggregate: Order, events: List<DomainEvent>) {
        // Use transaction to ensure consistency
        eventStore.transaction {
            // Save events
            eventStore.append(aggregate.id, events)
            
            // Create snapshot if needed
            val lastSnapshot = eventStore.getLatestSnapshot(aggregate.id)
            if (snapshotStrategy.shouldCreateSnapshot(aggregate, lastSnapshot)) {
                eventStore.saveSnapshot(Snapshot(
                    aggregateId = aggregate.id,
                    aggregateType = "Order",
                    aggregateVersion = aggregate.version,
                    snapshotData = Json.encodeToString(aggregate)
                ))
            }
        }
    }
}
```

## Snapshot Maintenance

### Snapshot Cleanup

Remove old snapshots to save storage:

```kotlin
class SnapshotCleanupService(private val eventStore: EventStore) {
    suspend fun cleanupOldSnapshots(keepLatestCount: Int = 3) {
        val aggregates = eventStore.getAllAggregateIds()
        
        aggregates.forEach { aggregateId ->
            val snapshots = eventStore.getSnapshotsForAggregate(aggregateId)
            
            if (snapshots.size > keepLatestCount) {
                // Keep only the latest snapshots
                val toDelete = snapshots
                    .sortedByDescending { it.createdAt }
                    .drop(keepLatestCount)
                
                toDelete.forEach { snapshot ->
                    eventStore.deleteSnapshot(snapshot.snapshotId)
                }
            }
        }
    }
}
```

### Snapshot Validation

Verify snapshot consistency:

```kotlin
class SnapshotValidator(private val eventStore: EventStore) {
    suspend fun validateSnapshot(snapshotId: String): Boolean {
        val snapshot = eventStore.getSnapshot(snapshotId) ?: return false
        
        // Reconstruct state from events
        val events = eventStore.getEventsSince(
            snapshot.aggregateId,
            snapshot.aggregateVersion
        )
        
        // Deserialize snapshot
        val snapshotState = Json.decodeFromString<Order>(snapshot.snapshotData)
        
        // Replay events
        events.forEach { snapshotState.applyEvent(it) }
        
        // Get current state from all events
        val allEvents = eventStore.getEvents(snapshot.aggregateId)
        val currentState = Order.fromEvents(allEvents)
        
        // Compare
        return snapshotState == currentState
    }
    
    suspend fun validateAllSnapshots(): List<String> {
        val invalidSnapshots = mutableListOf<String>()
        
        val snapshots = eventStore.getAllSnapshots()
        snapshots.forEach { snapshot ->
            if (!validateSnapshot(snapshot.snapshotId)) {
                invalidSnapshots.add(snapshot.snapshotId)
            }
        }
        
        return invalidSnapshots
    }
}
```

## Performance Optimization

### Snapshot Caching

```kotlin
class CachedSnapshotRepository(
    private val eventStore: EventStore,
    private val cache: Cache<String, Order>
) {
    suspend fun getAggregate(aggregateId: String): Order {
        // Check cache first
        cache.getIfPresent(aggregateId)?.let { return it }
        
        // Load from event store
        val order = loadFromEventStore(aggregateId)
        
        // Cache the result
        cache.put(aggregateId, order)
        
        return order
    }
    
    private suspend fun loadFromEventStore(aggregateId: String): Order {
        val snapshot = eventStore.getLatestSnapshot(aggregateId)
        val order = if (snapshot != null) {
            Json.decodeFromString<Order>(snapshot.snapshotData)
        } else {
            Order()
        }
        
        val events = if (snapshot != null) {
            eventStore.getEventsSince(aggregateId, snapshot.aggregateVersion)
        } else {
            eventStore.getEvents(aggregateId)
        }
        
        events.forEach { order.applyEvent(it) }
        return order
    }
}
```

### Batch Snapshot Creation

```kotlin
class BatchSnapshotService(
    private val eventStore: EventStore,
    private val snapshotStrategy: SnapshotStrategy
) {
    suspend fun createSnapshotsForAggregates(aggregateIds: List<String>) {
        aggregateIds.chunked(100).forEach { batch ->
            batch.parallelStream().forEach { aggregateId ->
                try {
                    val order = loadAggregate(aggregateId)
                    val lastSnapshot = eventStore.getLatestSnapshot(aggregateId)
                    
                    if (snapshotStrategy.shouldCreateSnapshot(order, lastSnapshot)) {
                        eventStore.saveSnapshot(Snapshot(
                            aggregateId = order.id,
                            aggregateType = "Order",
                            aggregateVersion = order.version,
                            snapshotData = Json.encodeToString(order)
                        ))
                    }
                } catch (e: Exception) {
                    logger.error("Error creating snapshot for $aggregateId", e)
                }
            }
        }
    }
}
```

## Monitoring Snapshots

### Snapshot Metrics

```kotlin
class SnapshotMetrics(private val meterRegistry: MeterRegistry) {
    fun recordSnapshotCreated(aggregateType: String) {
        meterRegistry.counter("snapshots.created", "type", aggregateType).increment()
    }
    
    fun recordSnapshotLoaded(aggregateType: String, eventCount: Int) {
        meterRegistry.counter("snapshots.loaded", "type", aggregateType).increment()
        meterRegistry.gauge("snapshot.events.replayed", "type", aggregateType) { eventCount.toDouble() }
    }
    
    fun recordReplayTime(duration: Duration) {
        meterRegistry.timer("snapshot.replay.duration").record(duration)
    }
}
```

## Best Practices

1. **Start without snapshots**: Add them only when needed
2. **Monitor performance**: Track replay times
3. **Use appropriate strategy**: Choose based on aggregate characteristics
4. **Validate snapshots**: Periodically verify consistency
5. **Clean up old snapshots**: Remove unnecessary snapshots
6. **Version snapshot schema**: Handle schema changes
7. **Test snapshot recovery**: Ensure snapshots work correctly

## Next Steps

- Learn about [Event Versioning](event-versioning-upcasting.md)
- Explore [Saga Patterns](saga-patterns.md) for distributed transactions
- Study [Event Store Design](event-store-design.md) for implementation details
