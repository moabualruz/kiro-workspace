# Saga Patterns for Distributed Transactions

## Overview

Sagas are a pattern for coordinating distributed transactions across multiple services or aggregates. Instead of using traditional ACID transactions, sagas use a sequence of local transactions coordinated through events or commands. This guide covers saga patterns and implementation strategies.

## Problem: Distributed Transactions

In microservices and event-sourced systems, you can't use traditional ACID transactions across service boundaries:

```
Traditional Transaction:
BEGIN TRANSACTION
  UPDATE orders SET status = 'CONFIRMED'
  UPDATE inventory SET quantity = quantity - 1
  UPDATE payments SET status = 'PROCESSED'
COMMIT

Problem: Can't span multiple services/aggregates
```

## Saga Pattern

A saga is a sequence of local transactions coordinated through events or commands:

```
Order Service          Inventory Service       Payment Service
     ↓                      ↓                        ↓
PlaceOrder          ReserveInventory        ProcessPayment
     ↓                      ↓                        ↓
OrderPlaced ────→ InventoryReserved ────→ PaymentProcessed
     ↓                      ↓                        ↓
Success            Success                  Success
```

## Saga Types

### 1. Choreography-Based Sagas

Services listen to events and trigger actions:

```
Order Service publishes OrderPlaced
     ↓
Inventory Service listens to OrderPlaced
     ↓
Inventory Service publishes InventoryReserved
     ↓
Payment Service listens to InventoryReserved
     ↓
Payment Service publishes PaymentProcessed
```

**Implementation:**

```kotlin
// Order Service
class PlaceOrderCommandHandler(
    private val orderRepository: OrderRepository,
    private val eventPublisher: EventPublisher
) {
    suspend fun handle(command: PlaceOrderCommand): Result<String> {
        val order = Order.create(command)
        orderRepository.save(order)
        
        // Publish event
        eventPublisher.publish(OrderPlaced(
            aggregateId = order.id,
            customerId = command.customerId,
            items = command.items,
            totalAmount = command.totalAmount
        ))
        
        return Result.success(order.id)
    }
}

// Inventory Service
class OrderPlacedEventHandler(
    private val inventoryService: InventoryService,
    private val eventPublisher: EventPublisher
) {
    suspend fun handle(event: OrderPlaced) {
        try {
            // Reserve inventory
            inventoryService.reserve(event.items)
            
            // Publish success event
            eventPublisher.publish(InventoryReserved(
                aggregateId = event.aggregateId,
                items = event.items
            ))
        } catch (e: Exception) {
            // Publish failure event
            eventPublisher.publish(InventoryReservationFailed(
                aggregateId = event.aggregateId,
                reason = e.message ?: "Unknown error"
            ))
        }
    }
}

// Payment Service
class InventoryReservedEventHandler(
    private val paymentService: PaymentService,
    private val eventPublisher: EventPublisher
) {
    suspend fun handle(event: InventoryReserved) {
        try {
            // Process payment
            paymentService.process(event.aggregateId, event.totalAmount)
            
            // Publish success event
            eventPublisher.publish(PaymentProcessed(
                aggregateId = event.aggregateId,
                amount = event.totalAmount
            ))
        } catch (e: Exception) {
            // Publish failure event
            eventPublisher.publish(PaymentFailed(
                aggregateId = event.aggregateId,
                reason = e.message ?: "Unknown error"
            ))
        }
    }
}
```

**Pros:**

- Loose coupling between services
- Simple to understand
- No central coordinator

**Cons:**

- Hard to track saga flow
- Difficult to debug
- Circular dependencies possible

### 2. Orchestration-Based Sagas

A central orchestrator coordinates the saga:

```
Saga Orchestrator
     ↓
Send PlaceOrder command to Order Service
     ↓
Receive OrderPlaced event
     ↓
Send ReserveInventory command to Inventory Service
     ↓
Receive InventoryReserved event
     ↓
Send ProcessPayment command to Payment Service
     ↓
Receive PaymentProcessed event
     ↓
Saga Complete
```

**Implementation:**

```kotlin
// Saga Definition
sealed class PlaceOrderSagaState {
    data class Started(val orderId: String, val command: PlaceOrderCommand) : PlaceOrderSagaState()
    data class OrderPlaced(val orderId: String, val command: PlaceOrderCommand) : PlaceOrderSagaState()
    data class InventoryReserved(val orderId: String, val command: PlaceOrderCommand) : PlaceOrderSagaState()
    data class PaymentProcessed(val orderId: String, val command: PlaceOrderCommand) : PlaceOrderSagaState()
    data class Failed(val orderId: String, val reason: String) : PlaceOrderSagaState()
}

// Saga Orchestrator
class PlaceOrderSagaOrchestrator(
    private val commandBus: CommandBus,
    private val eventBus: EventBus,
    private val sagaRepository: SagaRepository
) {
    suspend fun start(command: PlaceOrderCommand) {
        val sagaId = UUID.randomUUID().toString()
        var state: PlaceOrderSagaState = PlaceOrderSagaState.Started(sagaId, command)
        
        try {
            // Step 1: Place order
            val placeOrderResult = commandBus.execute(command)
            if (placeOrderResult.isFailure) {
                state = PlaceOrderSagaState.Failed(sagaId, "Failed to place order")
                saveSagaState(sagaId, state)
                return
            }
            
            val orderId = placeOrderResult.getOrNull() ?: return
            state = PlaceOrderSagaState.OrderPlaced(orderId, command)
            saveSagaState(sagaId, state)
            
            // Step 2: Reserve inventory
            val reserveResult = commandBus.execute(ReserveInventoryCommand(
                orderId = orderId,
                items = command.items
            ))
            
            if (reserveResult.isFailure) {
                // Compensate: cancel order
                commandBus.execute(CancelOrderCommand(orderId))
                state = PlaceOrderSagaState.Failed(sagaId, "Failed to reserve inventory")
                saveSagaState(sagaId, state)
                return
            }
            
            state = PlaceOrderSagaState.InventoryReserved(orderId, command)
            saveSagaState(sagaId, state)
            
            // Step 3: Process payment
            val paymentResult = commandBus.execute(ProcessPaymentCommand(
                orderId = orderId,
                amount = command.totalAmount
            ))
            
            if (paymentResult.isFailure) {
                // Compensate: release inventory and cancel order
                commandBus.execute(ReleaseInventoryCommand(orderId))
                commandBus.execute(CancelOrderCommand(orderId))
                state = PlaceOrderSagaState.Failed(sagaId, "Failed to process payment")
                saveSagaState(sagaId, state)
                return
            }
            
            state = PlaceOrderSagaState.PaymentProcessed(orderId, command)
            saveSagaState(sagaId, state)
            
            // Saga complete
            eventBus.publish(SagaCompleted(sagaId, orderId))
        } catch (e: Exception) {
            state = PlaceOrderSagaState.Failed(sagaId, e.message ?: "Unknown error")
            saveSagaState(sagaId, state)
        }
    }
    
    private suspend fun saveSagaState(sagaId: String, state: PlaceOrderSagaState) {
        sagaRepository.save(sagaId, state)
    }
}
```

**Pros:**

- Clear saga flow
- Easy to debug
- Centralized control

**Cons:**

- Central orchestrator is a bottleneck
- Tighter coupling
- More complex to implement

## Compensation (Rollback)

When a step fails, compensate by undoing previous steps:

```kotlin
sealed class PlaceOrderSagaStep {
    data class PlaceOrder(val command: PlaceOrderCommand) : PlaceOrderSagaStep()
    data class ReserveInventory(val orderId: String, val items: List<OrderItem>) : PlaceOrderSagaStep()
    data class ProcessPayment(val orderId: String, val amount: BigDecimal) : PlaceOrderSagaStep()
}

class PlaceOrderSagaWithCompensation(
    private val commandBus: CommandBus,
    private val sagaRepository: SagaRepository
) {
    suspend fun execute(command: PlaceOrderCommand) {
        val sagaId = UUID.randomUUID().toString()
        val completedSteps = mutableListOf<PlaceOrderSagaStep>()
        
        try {
            // Step 1: Place order
            val orderId = commandBus.execute(command).getOrThrow()
            completedSteps.add(PlaceOrderSagaStep.PlaceOrder(command))
            
            // Step 2: Reserve inventory
            commandBus.execute(ReserveInventoryCommand(orderId, command.items)).getOrThrow()
            completedSteps.add(PlaceOrderSagaStep.ReserveInventory(orderId, command.items))
            
            // Step 3: Process payment
            commandBus.execute(ProcessPaymentCommand(orderId, command.totalAmount)).getOrThrow()
            completedSteps.add(PlaceOrderSagaStep.ProcessPayment(orderId, command.totalAmount))
            
            // All steps succeeded
            sagaRepository.markAsCompleted(sagaId)
        } catch (e: Exception) {
            // Compensate in reverse order
            compensate(completedSteps)
            sagaRepository.markAsFailed(sagaId, e.message ?: "Unknown error")
        }
    }
    
    private suspend fun compensate(completedSteps: List<PlaceOrderSagaStep>) {
        // Reverse order
        completedSteps.reversed().forEach { step ->
            when (step) {
                is PlaceOrderSagaStep.PlaceOrder -> {
                    // Cancel order
                    commandBus.execute(CancelOrderCommand(step.command.orderId))
                }
                is PlaceOrderSagaStep.ReserveInventory -> {
                    // Release inventory
                    commandBus.execute(ReleaseInventoryCommand(step.orderId))
                }
                is PlaceOrderSagaStep.ProcessPayment -> {
                    // Refund payment
                    commandBus.execute(RefundPaymentCommand(step.orderId, step.amount))
                }
            }
        }
    }
}
```

## Saga State Management

### Persisting Saga State

```kotlin
interface SagaRepository {
    suspend fun save(sagaId: String, state: SagaState)
    suspend fun get(sagaId: String): SagaState?
    suspend fun markAsCompleted(sagaId: String)
    suspend fun markAsFailed(sagaId: String, reason: String)
}

class PostgresSagaRepository(private val dataSource: DataSource) : SagaRepository {
    override suspend fun save(sagaId: String, state: SagaState) {
        withContext(Dispatchers.IO) {
            dataSource.connection.use { conn ->
                conn.prepareStatement("""
                    INSERT INTO sagas (saga_id, state, created_at, updated_at)
                    VALUES (?, ?, ?, ?)
                    ON CONFLICT (saga_id) DO UPDATE SET state = ?, updated_at = ?
                """).use { stmt ->
                    stmt.setString(1, sagaId)
                    stmt.setString(2, Json.encodeToString(state))
                    stmt.setTimestamp(3, Timestamp.from(Instant.now()))
                    stmt.setTimestamp(4, Timestamp.from(Instant.now()))
                    stmt.setString(5, Json.encodeToString(state))
                    stmt.setTimestamp(6, Timestamp.from(Instant.now()))
                    stmt.executeUpdate()
                }
            }
        }
    }
    
    override suspend fun get(sagaId: String): SagaState? {
        return withContext(Dispatchers.IO) {
            dataSource.connection.use { conn ->
                conn.prepareStatement("""
                    SELECT state FROM sagas WHERE saga_id = ?
                """).use { stmt ->
                    stmt.setString(1, sagaId)
                    stmt.executeQuery().use { rs ->
                        if (rs.next()) {
                            Json.decodeFromString(rs.getString(1))
                        } else null
                    }
                }
            }
        }
    }
}
```

### Saga Schema

```sql
CREATE TABLE sagas (
    saga_id UUID PRIMARY KEY,
    saga_type VARCHAR(255) NOT NULL,
    state JSONB NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'RUNNING',
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL,
    completed_at TIMESTAMP
);

CREATE INDEX idx_sagas_status ON sagas(status);
CREATE INDEX idx_sagas_created_at ON sagas(created_at);
```

## Handling Timeouts

```kotlin
class SagaTimeoutHandler(
    private val sagaRepository: SagaRepository,
    private val commandBus: CommandBus,
    private val timeoutMinutes: Int = 30
) {
    suspend fun handleTimeouts() {
        while (true) {
            val timedOutSagas = sagaRepository.getTimedOutSagas(timeoutMinutes)
            
            timedOutSagas.forEach { saga ->
                try {
                    // Compensate
                    compensateSaga(saga)
                    sagaRepository.markAsFailed(saga.id, "Timeout")
                } catch (e: Exception) {
                    logger.error("Error handling saga timeout", e)
                }
            }
            
            delay(60000)  // Check every minute
        }
    }
    
    private suspend fun compensateSaga(saga: SagaState) {
        // Reverse completed steps
        saga.completedSteps.reversed().forEach { step ->
            // Execute compensation command
        }
    }
}
```

## Idempotency in Sagas

Ensure saga steps are idempotent:

```kotlin
data class PlaceOrderCommand(
    val idempotencyKey: String,  // Unique key
    val customerId: String,
    val items: List<OrderItem>
)

class IdempotentPlaceOrderCommandHandler(
    private val orderRepository: OrderRepository
) {
    suspend fun handle(command: PlaceOrderCommand): Result<String> {
        // Check if already processed
        val existingOrder = orderRepository.findByIdempotencyKey(command.idempotencyKey)
        if (existingOrder != null) {
            return Result.success(existingOrder.id)
        }
        
        // Process command
        val order = Order.create(command)
        orderRepository.save(order)
        
        return Result.success(order.id)
    }
}
```

## Monitoring Sagas

```kotlin
class SagaMetrics(private val meterRegistry: MeterRegistry) {
    fun recordSagaStarted(sagaType: String) {
        meterRegistry.counter("sagas.started", "type", sagaType).increment()
    }
    
    fun recordSagaCompleted(sagaType: String, duration: Duration) {
        meterRegistry.counter("sagas.completed", "type", sagaType).increment()
        meterRegistry.timer("sagas.duration", "type", sagaType).record(duration)
    }
    
    fun recordSagaFailed(sagaType: String, reason: String) {
        meterRegistry.counter("sagas.failed", "type", sagaType, "reason", reason).increment()
    }
    
    fun recordCompensation(sagaType: String) {
        meterRegistry.counter("sagas.compensated", "type", sagaType).increment()
    }
}
```

## Saga Patterns Comparison

| Aspect | Choreography | Orchestration |
|--------|--------------|---------------|
| Coupling | Loose | Tight |
| Complexity | Simple | Complex |
| Debugging | Hard | Easy |
| Scalability | Good | Limited |
| Centralization | None | Central |
| Testing | Difficult | Easier |

## When to Use Sagas

Use sagas when:

- You need distributed transactions across services
- You're using event sourcing
- You have complex multi-step workflows
- You need to handle failures and compensations

## When NOT to Use Sagas

Avoid sagas for:

- Simple operations within a single service
- Real-time consistency requirements
- Simple CRUD operations

## Best Practices

1. **Keep sagas simple**: Break complex sagas into smaller ones
2. **Make steps idempotent**: Handle retries safely
3. **Use timeouts**: Prevent sagas from hanging
4. **Monitor sagas**: Track progress and failures
5. **Test compensation**: Ensure rollback works
6. **Document saga flow**: Make it clear and understandable
7. **Use correlation IDs**: Track saga execution

## Next Steps

- Learn about [Event Store Design](event-store-design.md)
- Explore [CQRS](cqrs-command-query.md) for command handling
- Study [Eventual Consistency](eventual-consistency.md) for handling delays
