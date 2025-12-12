# Saga Pattern with Kafka

## Overview

The Saga pattern manages distributed transactions across multiple services by breaking them into a sequence of local transactions, each publishing events that trigger the next step. If a step fails, compensating transactions undo the changes.

## Saga Types

### Choreography-Based Saga

- Services react to events from other services
- No central coordinator
- Loosely coupled
- Harder to track and debug

### Orchestration-Based Saga

- Central orchestrator coordinates the saga
- Explicit workflow definition
- Easier to track and debug
- Single point of failure

## Choreography Implementation

### Example: Order Saga

```
Order Created → Reserve Inventory → Process Payment → Ship Order
     ↓               ↓                    ↓               ↓
  Success         Success              Success         Success
     ↓               ↓                    ↓               ↓
  [Next]          [Next]               [Next]          [Complete]
     
  Failure         Failure              Failure         Failure
     ↓               ↓                    ↓               ↓
  [Cancel]    [Release Inventory]  [Refund Payment] [Cancel Shipment]
```

### Events

```kotlin
// Success events
data class OrderCreatedEvent(...)
data class InventoryReservedEvent(...)
data class PaymentProcessedEvent(...)
data class OrderShippedEvent(...)

// Failure events
data class InventoryReservationFailedEvent(...)
data class PaymentFailedEvent(...)
data class ShipmentFailedEvent(...)

// Compensation events
data class InventoryReleasedEvent(...)
data class PaymentRefundedEvent(...)
data class OrderCancelledEvent(...)
```

### Service Implementations

```kotlin
// Order Service
@Service
class OrderService(
    private val orderRepository: OrderRepository,
    private val eventPublisher: EventPublisher
) {
    
    @Transactional
    fun createOrder(command: CreateOrderCommand): UUID {
        val order = Order(
            orderId = UUID.randomUUID(),
            customerId = command.customerId,
            items = command.items,
            status = OrderStatus.PENDING,
            sagaId = UUID.randomUUID()
        )
        orderRepository.save(order)
        
        // Publish event to start saga
        eventPublisher.publish(OrderCreatedEvent(
            sagaId = order.sagaId,
            orderId = order.orderId,
            items = order.items
        ))
        
        return order.orderId
    }
    
    @KafkaListener(topics = ["inventory.reservation.failed"])
    fun handleInventoryReservationFailed(event: InventoryReservationFailedEvent) {
        val order = orderRepository.findBySagaId(event.sagaId)
        order.status = OrderStatus.CANCELLED
        orderRepository.save(order)
        
        eventPublisher.publish(OrderCancelledEvent(
            sagaId = event.sagaId,
            orderId = order.orderId,
            reason = "Inventory not available"
        ))
    }
}

// Inventory Service
@Service
class InventoryService(
    private val inventoryRepository: InventoryRepository,
    private val eventPublisher: EventPublisher
) {
    
    @KafkaListener(topics = ["orders.order.created"])
    @Transactional
    fun handleOrderCreated(event: OrderCreatedEvent) {
        try {
            // Reserve inventory
            event.items.forEach { item ->
                val inventory = inventoryRepository.findByProductId(item.productId)
                if (inventory.available < item.quantity) {
                    throw InsufficientInventoryException(item.productId)
                }
                inventory.reserved += item.quantity
                inventory.available -= item.quantity
                inventoryRepository.save(inventory)
            }
            
            // Publish success event
            eventPublisher.publish(InventoryReservedEvent(
                sagaId = event.sagaId,
                orderId = event.orderId,
                items = event.items
            ))
            
        } catch (e: InsufficientInventoryException) {
            // Publish failure event
            eventPublisher.publish(InventoryReservationFailedEvent(
                sagaId = event.sagaId,
                orderId = event.orderId,
                reason = e.message
            ))
        }
    }
    
    @KafkaListener(topics = ["payments.payment.failed"])
    @Transactional
    fun handlePaymentFailed(event: PaymentFailedEvent) {
        // Compensate: Release reserved inventory
        val order = orderService.getOrder(event.orderId)
        order.items.forEach { item ->
            val inventory = inventoryRepository.findByProductId(item.productId)
            inventory.reserved -= item.quantity
            inventory.available += item.quantity
            inventoryRepository.save(inventory)
        }
        
        eventPublisher.publish(InventoryReleasedEvent(
            sagaId = event.sagaId,
            orderId = event.orderId
        ))
    }
}

// Payment Service
@Service
class PaymentService(
    private val paymentRepository: PaymentRepository,
    private val eventPublisher: EventPublisher
) {
    
    @KafkaListener(topics = ["inventory.inventory.reserved"])
    @Transactional
    fun handleInventoryReserved(event: InventoryReservedEvent) {
        try {
            // Process payment
            val payment = Payment(
                paymentId = UUID.randomUUID(),
                orderId = event.orderId,
                amount = calculateAmount(event.items),
                status = PaymentStatus.PROCESSING
            )
            paymentRepository.save(payment)
            
            // Call payment gateway
            paymentGateway.charge(payment)
            
            payment.status = PaymentStatus.COMPLETED
            paymentRepository.save(payment)
            
            // Publish success event
            eventPublisher.publish(PaymentProcessedEvent(
                sagaId = event.sagaId,
                orderId = event.orderId,
                paymentId = payment.paymentId
            ))
            
        } catch (e: PaymentException) {
            // Publish failure event
            eventPublisher.publish(PaymentFailedEvent(
                sagaId = event.sagaId,
                orderId = event.orderId,
                reason = e.message
            ))
        }
    }
}
```

## Orchestration Implementation

### Saga Orchestrator

```kotlin
@Entity
@Table(name = "saga_instances")
data class SagaInstance(
    @Id
    val sagaId: UUID,
    val sagaType: String,
    val status: SagaStatus,
    val currentStep: String,
    @Column(columnDefinition = "jsonb")
    val data: String, // Saga state
    val createdAt: Instant = Instant.now(),
    val updatedAt: Instant = Instant.now()
)

enum class SagaStatus {
    STARTED, IN_PROGRESS, COMPLETED, COMPENSATING, FAILED
}

@Service
class OrderSagaOrchestrator(
    private val sagaRepository: SagaInstanceRepository,
    private val eventPublisher: EventPublisher
) {
    
    fun startOrderSaga(command: CreateOrderCommand): UUID {
        val sagaId = UUID.randomUUID()
        
        // Create saga instance
        val saga = SagaInstance(
            sagaId = sagaId,
            sagaType = "OrderSaga",
            status = SagaStatus.STARTED,
            currentStep = "CreateOrder",
            data = objectMapper.writeValueAsString(command)
        )
        sagaRepository.save(saga)
        
        // Start first step
        eventPublisher.publish(CreateOrderCommand(
            sagaId = sagaId,
            customerId = command.customerId,
            items = command.items
        ))
        
        return sagaId
    }
    
    @KafkaListener(topics = ["orders.order.created"])
    fun handleOrderCreated(event: OrderCreatedEvent) {
        val saga = sagaRepository.findById(event.sagaId).orElseThrow()
        
        // Update saga state
        saga.currentStep = "ReserveInventory"
        saga.status = SagaStatus.IN_PROGRESS
        sagaRepository.save(saga)
        
        // Trigger next step
        eventPublisher.publish(ReserveInventoryCommand(
            sagaId = event.sagaId,
            orderId = event.orderId,
            items = event.items
        ))
    }
    
    @KafkaListener(topics = ["inventory.inventory.reserved"])
    fun handleInventoryReserved(event: InventoryReservedEvent) {
        val saga = sagaRepository.findById(event.sagaId).orElseThrow()
        
        saga.currentStep = "ProcessPayment"
        sagaRepository.save(saga)
        
        eventPublisher.publish(ProcessPaymentCommand(
            sagaId = event.sagaId,
            orderId = event.orderId,
            amount = calculateAmount(event.items)
        ))
    }
    
    @KafkaListener(topics = ["payments.payment.processed"])
    fun handlePaymentProcessed(event: PaymentProcessedEvent) {
        val saga = sagaRepository.findById(event.sagaId).orElseThrow()
        
        saga.currentStep = "ShipOrder"
        sagaRepository.save(saga)
        
        eventPublisher.publish(ShipOrderCommand(
            sagaId = event.sagaId,
            orderId = event.orderId
        ))
    }
    
    @KafkaListener(topics = ["shipping.order.shipped"])
    fun handleOrderShipped(event: OrderShippedEvent) {
        val saga = sagaRepository.findById(event.sagaId).orElseThrow()
        
        saga.status = SagaStatus.COMPLETED
        saga.currentStep = "Completed"
        sagaRepository.save(saga)
    }
    
    // Compensation handlers
    @KafkaListener(topics = ["inventory.reservation.failed"])
    fun handleInventoryReservationFailed(event: InventoryReservationFailedEvent) {
        val saga = sagaRepository.findById(event.sagaId).orElseThrow()
        
        saga.status = SagaStatus.COMPENSATING
        saga.currentStep = "CancelOrder"
        sagaRepository.save(saga)
        
        eventPublisher.publish(CancelOrderCommand(
            sagaId = event.sagaId,
            orderId = event.orderId,
            reason = event.reason
        ))
    }
    
    @KafkaListener(topics = ["payments.payment.failed"])
    fun handlePaymentFailed(event: PaymentFailedEvent) {
        val saga = sagaRepository.findById(event.sagaId).orElseThrow()
        
        saga.status = SagaStatus.COMPENSATING
        saga.currentStep = "ReleaseInventory"
        sagaRepository.save(saga)
        
        eventPublisher.publish(ReleaseInventoryCommand(
            sagaId = event.sagaId,
            orderId = event.orderId
        ))
    }
}
```

## Saga State Machine

### Defining Saga Steps

```kotlin
data class SagaStep(
    val name: String,
    val command: (SagaData) -> Any,
    val compensation: ((SagaData) -> Any)?
)

class OrderSagaDefinition {
    val steps = listOf(
        SagaStep(
            name = "CreateOrder",
            command = { data -> CreateOrderCommand(data.customerId, data.items) },
            compensation = { data -> CancelOrderCommand(data.orderId) }
        ),
        SagaStep(
            name = "ReserveInventory",
            command = { data -> ReserveInventoryCommand(data.orderId, data.items) },
            compensation = { data -> ReleaseInventoryCommand(data.orderId) }
        ),
        SagaStep(
            name = "ProcessPayment",
            command = { data -> ProcessPaymentCommand(data.orderId, data.amount) },
            compensation = { data -> RefundPaymentCommand(data.paymentId) }
        ),
        SagaStep(
            name = "ShipOrder",
            command = { data -> ShipOrderCommand(data.orderId) },
            compensation = null // Cannot compensate shipping
        )
    )
}
```

## Monitoring and Recovery

### Saga Monitor

```kotlin
@Service
class SagaMonitor(
    private val sagaRepository: SagaInstanceRepository,
    private val alertService: AlertService
) {
    
    @Scheduled(fixedDelay = 60000) // Every minute
    fun monitorStuckSagas() {
        val cutoffTime = Instant.now().minus(5, ChronoUnit.MINUTES)
        val stuckSagas = sagaRepository.findByStatusAndUpdatedAtBefore(
            SagaStatus.IN_PROGRESS,
            cutoffTime
        )
        
        stuckSagas.forEach { saga ->
            alertService.sendAlert(
                severity = AlertSeverity.WARNING,
                message = "Saga ${saga.sagaId} stuck at step ${saga.currentStep} for > 5 minutes"
            )
        }
    }
    
    @Scheduled(fixedDelay = 300000) // Every 5 minutes
    fun monitorFailedSagas() {
        val failedSagas = sagaRepository.findByStatus(SagaStatus.FAILED)
        
        if (failedSagas.isNotEmpty()) {
            alertService.sendAlert(
                severity = AlertSeverity.CRITICAL,
                message = "${failedSagas.size} sagas in FAILED state"
            )
        }
    }
}
```

## Best Practices

1. **Use saga IDs**: Track related events with correlation ID
2. **Implement idempotent operations**: Handle duplicate events
3. **Design compensating transactions**: Plan for rollback
4. **Monitor saga progress**: Track stuck or failed sagas
5. **Use timeouts**: Detect and handle stuck steps
6. **Log saga state**: Maintain audit trail
7. **Test failure scenarios**: Verify compensation logic
8. **Handle partial failures**: Design for eventual consistency
9. **Use orchestration for complex sagas**: Easier to manage
10. **Document saga flows**: Maintain clear documentation

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Event Sourcing](./event-sourcing.md)
- [Outbox Pattern](./outbox-pattern.md)
- [CQRS with Kafka](./cqrs-kafka.md)
