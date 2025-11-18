# Event Store Design

## Overview

The event store is the persistent storage for all domain events. Designing an efficient event store is critical for event sourcing systems. This guide covers design patterns, implementation strategies, and performance considerations.

## Event Store Requirements

An event store must provide:

1. **Append-Only Storage**: Events are never modified or deleted
2. **Ordering Guarantees**: Events are stored in order within an aggregate stream
3. **Efficient Retrieval**: Fast access to events by aggregate ID
4. **Snapshot Support**: Optional snapshots for performance optimization
5. **Concurrency Control**: Handle concurrent writes safely
6. **Durability**: Guarantee event persistence
7. **Scalability**: Support large volumes of events

## Event Store Schema

### PostgreSQL Event Store

```sql
-- Events table
CREATE TABLE events (
    event_id UUID PRIMARY KEY,
    aggregate_id UUID NOT NULL,
    aggregate_type VARCHAR(255) NOT NULL,
    event_type VARCHAR(255) NOT NULL,
    event_version INT NOT NULL,
    event_data JSONB NOT NULL,
    metadata JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    sequence_number BIGSERIAL UNIQUE NOT NULL
);

-- Indexes for efficient querying
CREATE INDEX idx_events_aggregate_id ON events(aggregate_id);
CREATE INDEX idx_events_aggregate_type ON events(aggregate_type);
CREATE INDEX idx_events_created_at ON events(created_at);
CREATE INDEX idx_events_sequence_number ON events(sequence_number);

-- Snapshots table
CREATE TABLE snapshots (
    snapshot_id UUID PRIMARY KEY,
    aggregate_id UUID NOT NULL,
    aggregate_type VARCHAR(255) NOT NULL,
    snapshot_version INT NOT NULL,
    snapshot_data JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(aggregate_id, aggregate_type)
);

-- Projections state table
CREATE TABLE projection_state (
    projection_name VARCHAR(255) PRIMARY KEY,
    last_processed_sequence BIGINT NOT NULL,
    last_updated TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

### Key Design Decisions

**Event ID**: Unique identifier for each event

- Use UUID for distributed systems
- Enables deduplication

**Aggregate ID**: Identifies which aggregate the event belongs to

- Enables efficient retrieval of aggregate history
- Partitioning key for scaling

**Sequence Number**: Global ordering of all events

- Enables efficient projection updates
- Supports event replay in order

**Event Data**: Serialized event payload

- Use JSON for flexibility
- Include all data needed to understand the event

**Metadata**: Additional context

- Correlation IDs for tracing
- User information for audit
- Source system information

## Event Store Implementation

### Basic Event Store Interface

```kotlin
interface EventStore {
    // Append events
    suspend fun append(aggregateId: String, events: List<DomainEvent>): Long
    
    // Retrieve events
    suspend fun getEvents(aggregateId: String): List<DomainEvent>
    suspend fun getEventsSince(aggregateId: String, version: Int): List<DomainEvent>
    suspend fun getEventsUntil(aggregateId: String, timestamp: Instant): List<DomainEvent>
    
    // Get all events for projections
    suspend fun getAllEventsSince(sequence: Long): List<DomainEvent>
    
    // Snapshots
    suspend fun saveSnapshot(snapshot: Snapshot)
    suspend fun getLatestSnapshot(aggregateId: String): Snapshot?
    
    // Projections
    suspend fun getProjectionState(projectionName: String): ProjectionState?
    suspend fun updateProjectionState(projectionName: String, sequence: Long)
}
```

### PostgreSQL Implementation

```kotlin
class PostgresEventStore(private val dataSource: DataSource) : EventStore {
    
    suspend fun append(aggregateId: String, events: List<DomainEvent>): Long {
        return withContext(Dispatchers.IO) {
            dataSource.connection.use { conn ->
                conn.prepareStatement("""
                    INSERT INTO events (event_id, aggregate_id, aggregate_type, event_type, 
                                       event_version, event_data, metadata, created_at)
                    VALUES (?, ?, ?, ?, ?, ?, ?, ?)
                """).use { stmt ->
                    var lastSequence = 0L
                    events.forEach { event ->
                        stmt.setObject(1, UUID.randomUUID())
                        stmt.setObject(2, UUID.fromString(aggregateId))
                        stmt.setString(3, event::class.simpleName)
                        stmt.setString(4, event::class.simpleName)
                        stmt.setInt(5, event.version)
                        stmt.setString(6, Json.encodeToString(event))
                        stmt.setString(7, Json.encodeToString(mapOf(
                            "timestamp" to event.timestamp,
                            "userId" to getCurrentUserId()
                        )))
                        stmt.setTimestamp(8, Timestamp.from(Instant.now()))
                        stmt.addBatch()
                    }
                    stmt.executeBatch()
                    
                    // Get last sequence number
                    conn.createStatement().use { stmt2 ->
                        stmt2.executeQuery("SELECT MAX(sequence_number) FROM events")
                            .use { rs ->
                                if (rs.next()) lastSequence = rs.getLong(1)
                            }
                    }
                    lastSequence
                }
            }
        }
    }
    
    suspend fun getEvents(aggregateId: String): List<DomainEvent> {
        return withContext(Dispatchers.IO) {
            dataSource.connection.use { conn ->
                conn.prepareStatement("""
                    SELECT event_data FROM events 
                    WHERE aggregate_id = ? 
                    ORDER BY sequence_number ASC
                """).use { stmt ->
                    stmt.setObject(1, UUID.fromString(aggregateId))
                    stmt.executeQuery().use { rs ->
                        val events = mutableListOf<DomainEvent>()
                        while (rs.next()) {
                            val eventJson = rs.getString(1)
                            events.add(Json.decodeFromString(eventJson))
                        }
                        events
                    }
                }
            }
        }
    }
    
    suspend fun getAllEventsSince(sequence: Long): List<DomainEvent> {
        return withContext(Dispatchers.IO) {
            dataSource.connection.use { conn ->
                conn.prepareStatement("""
                    SELECT event_data FROM events 
                    WHERE sequence_number > ? 
                    ORDER BY sequence_number ASC
                """).use { stmt ->
                    stmt.setLong(1, sequence)
                    stmt.executeQuery().use { rs ->
                        val events = mutableListOf<DomainEvent>()
                        while (rs.next()) {
                            val eventJson = rs.getString(1)
                            events.add(Json.decodeFromString(eventJson))
                        }
                        events
                    }
                }
            }
        }
    }
    
    suspend fun saveSnapshot(snapshot: Snapshot) {
        withContext(Dispatchers.IO) {
            dataSource.connection.use { conn ->
                conn.prepareStatement("""
                    INSERT INTO snapshots (snapshot_id, aggregate_id, aggregate_type, 
                                          snapshot_version, snapshot_data, created_at)
                    VALUES (?, ?, ?, ?, ?, ?)
                    ON CONFLICT (aggregate_id, aggregate_type) 
                    DO UPDATE SET snapshot_version = ?, snapshot_data = ?, created_at = ?
                """).use { stmt ->
                    stmt.setObject(1, UUID.randomUUID())
                    stmt.setObject(2, UUID.fromString(snapshot.aggregateId))
                    stmt.setString(3, snapshot.aggregateType)
                    stmt.setInt(4, snapshot.version)
                    stmt.setString(5, Json.encodeToString(snapshot.data))
                    stmt.setTimestamp(6, Timestamp.from(Instant.now()))
                    stmt.setInt(7, snapshot.version)
                    stmt.setString(8, Json.encodeToString(snapshot.data))
                    stmt.setTimestamp(9, Timestamp.from(Instant.now()))
                    stmt.executeUpdate()
                }
            }
        }
    }
}

data class Snapshot(
    val aggregateId: String,
    val aggregateType: String,
    val version: Int,
    val data: Any
)
```

## Concurrency Control

### Optimistic Locking

Prevent concurrent modifications using version numbers:

```kotlin
suspend fun appendWithVersionCheck(
    aggregateId: String,
    expectedVersion: Int,
    events: List<DomainEvent>
): Result<Long> {
    return try {
        dataSource.connection.use { conn ->
            conn.autoCommit = false
            try {
                // Check current version
                val currentVersion = conn.prepareStatement("""
                    SELECT MAX(event_version) FROM events WHERE aggregate_id = ?
                """).use { stmt ->
                    stmt.setObject(1, UUID.fromString(aggregateId))
                    stmt.executeQuery().use { rs ->
                        if (rs.next()) rs.getInt(1) else 0
                    }
                }
                
                if (currentVersion != expectedVersion) {
                    conn.rollback()
                    return Result.failure(ConcurrencyException("Version mismatch"))
                }
                
                // Append events
                append(aggregateId, events)
                conn.commit()
                Result.success(currentVersion + events.size.toLong())
            } catch (e: Exception) {
                conn.rollback()
                Result.failure(e)
            }
        }
    } catch (e: Exception) {
        Result.failure(e)
    }
}
```

## Performance Optimization

### 1. Indexing Strategy

```sql
-- Aggregate lookup (most common query)
CREATE INDEX idx_events_aggregate_id ON events(aggregate_id);

-- Projection updates
CREATE INDEX idx_events_sequence_number ON events(sequence_number);

-- Time-based queries
CREATE INDEX idx_events_created_at ON events(created_at);

-- Composite index for common queries
CREATE INDEX idx_events_aggregate_sequence ON events(aggregate_id, sequence_number);
```

### 2. Partitioning

For large event stores, partition by time or aggregate:

```sql
-- Partition by month
CREATE TABLE events_2024_01 PARTITION OF events
    FOR VALUES FROM ('2024-01-01') TO ('2024-02-01');

CREATE TABLE events_2024_02 PARTITION OF events
    FOR VALUES FROM ('2024-02-01') TO ('2024-03-01');
```

### 3. Archival Strategy

Archive old events to reduce active table size:

```kotlin
suspend fun archiveOldEvents(beforeDate: Instant) {
    withContext(Dispatchers.IO) {
        dataSource.connection.use { conn ->
            // Copy to archive table
            conn.createStatement().use { stmt ->
                stmt.execute("""
                    INSERT INTO events_archive 
                    SELECT * FROM events WHERE created_at < ?
                """)
            }
            
            // Delete from active table
            conn.prepareStatement("""
                DELETE FROM events WHERE created_at < ?
            """).use { stmt ->
                stmt.setTimestamp(1, Timestamp.from(beforeDate))
                stmt.executeUpdate()
            }
        }
    }
}
```

## Event Serialization

### JSON Serialization

```kotlin
@Serializable
sealed class DomainEvent {
    abstract val aggregateId: String
    abstract val eventId: String
    abstract val timestamp: Instant
    abstract val version: Int
}

@Serializable
data class OrderPlaced(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    override val version: Int = 1,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
) : DomainEvent()

// Serialization
val json = Json.encodeToString(event)

// Deserialization
val event = Json.decodeFromString<DomainEvent>(json)
```

## Event Store Patterns

### 1. Event Sourcing with Snapshots

```kotlin
class AggregateRepository(private val eventStore: EventStore) {
    suspend fun getAggregate(aggregateId: String): Order {
        // Try to load snapshot
        val snapshot = eventStore.getLatestSnapshot(aggregateId)
        
        val order = if (snapshot != null) {
            // Deserialize snapshot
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
    
    suspend fun save(aggregate: Order, events: List<DomainEvent>) {
        eventStore.append(aggregate.id, events)
        
        // Create snapshot every 100 events
        if (aggregate.version % 100 == 0) {
            eventStore.saveSnapshot(Snapshot(
                aggregateId = aggregate.id,
                aggregateType = "Order",
                version = aggregate.version,
                data = aggregate
            ))
        }
    }
}
```

### 2. Event Deduplication

```kotlin
suspend fun appendWithDeduplication(
    aggregateId: String,
    events: List<DomainEvent>
): Long {
    return dataSource.connection.use { conn ->
        conn.prepareStatement("""
            INSERT INTO events (event_id, aggregate_id, aggregate_type, event_type, 
                               event_version, event_data, metadata, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (event_id) DO NOTHING
        """).use { stmt ->
            events.forEach { event ->
                stmt.setObject(1, UUID.fromString(event.eventId))
                stmt.setObject(2, UUID.fromString(aggregateId))
                stmt.setString(3, event::class.simpleName)
                stmt.setString(4, event::class.simpleName)
                stmt.setInt(5, event.version)
                stmt.setString(6, Json.encodeToString(event))
                stmt.setString(7, "{}")
                stmt.setTimestamp(8, Timestamp.from(Instant.now()))
                stmt.addBatch()
            }
            stmt.executeBatch()
        }
        
        // Return last sequence
        conn.createStatement().use { stmt ->
            stmt.executeQuery("SELECT MAX(sequence_number) FROM events")
                .use { rs ->
                    if (rs.next()) rs.getLong(1) else 0L
                }
        }
    }
}
```

## Monitoring and Maintenance

### Event Store Metrics

```kotlin
class EventStoreMetrics(private val meterRegistry: MeterRegistry) {
    fun recordEventAppend(count: Int, duration: Duration) {
        meterRegistry.counter("events.appended", "count", count.toString()).increment()
        meterRegistry.timer("events.append.duration").record(duration)
    }
    
    fun recordEventRetrieval(count: Int, duration: Duration) {
        meterRegistry.counter("events.retrieved", "count", count.toString()).increment()
        meterRegistry.timer("events.retrieval.duration").record(duration)
    }
    
    fun recordSnapshotCreated() {
        meterRegistry.counter("snapshots.created").increment()
    }
}
```

### Health Checks

```kotlin
class EventStoreHealthCheck(private val eventStore: EventStore) : HealthIndicator {
    override suspend fun health(): Health {
        return try {
            val testEvent = TestEvent(UUID.randomUUID().toString())
            eventStore.append(testEvent.aggregateId, listOf(testEvent))
            Health.up().build()
        } catch (e: Exception) {
            Health.down().withException(e).build()
        }
    }
}
```

## Next Steps

- Learn about [Event Replay and Projections](event-replay-projections.md)
- Explore [Snapshot Strategies](snapshot-strategies.md) for performance
- Study [Event Versioning](event-versioning-upcasting.md) for schema evolution
