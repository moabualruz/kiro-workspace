# Kafka Streams

## Overview

Kafka Streams is a client library for building stream processing applications that transform and analyze data stored in Kafka. It provides a high-level DSL for common operations like filtering, mapping, aggregating, and joining streams.

## Core Concepts

### Streams vs Tables

**KStream**: Unbounded sequence of events (insert-only)

- Represents a changelog of events
- Each record is independent
- Example: Order events, payment transactions

**KTable**: Changelog stream with latest value per key

- Represents current state
- Updates overwrite previous values
- Example: User profiles, product inventory

**GlobalKTable**: Replicated KTable across all instances

- Fully replicated on every application instance
- Used for reference data joins
- Example: Product catalog, configuration

## Basic Stream Processing

### Simple Filtering and Mapping

```kotlin
import org.apache.kafka.streams.KafkaStreams
import org.apache.kafka.streams.StreamsBuilder
import org.apache.kafka.streams.StreamsConfig
import org.apache.kafka.streams.kstream.KStream
import java.util.Properties

fun createSimpleStream() {
    val props = Properties().apply {
        put(StreamsConfig.APPLICATION_ID_CONFIG, "order-processor")
        put(StreamsConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
        put(StreamsConfig.DEFAULT_KEY_SERDE_CLASS_CONFIG, Serdes.String().javaClass)
        put(StreamsConfig.DEFAULT_VALUE_SERDE_CLASS_CONFIG, JsonSerde::class.java)
    }
    
    val builder = StreamsBuilder()
    
    // Read from input topic
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    
    // Filter high-value orders
    val highValueOrders = orders.filter { _, order ->
        order.totalAmount > BigDecimal("1000")
    }
    
    // Map to different format
    val orderSummaries = highValueOrders.mapValues { order ->
        OrderSummary(
            orderId = order.orderId,
            customerId = order.customerId,
            totalAmount = order.totalAmount,
            itemCount = order.items.size
        )
    }
    
    // Write to output topic
    orderSummaries.to("orders.high-value-summaries")
    
    val streams = KafkaStreams(builder.build(), props)
    streams.start()
}
```

### Branching Streams

```kotlin
fun branchOrders() {
    val builder = StreamsBuilder()
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    
    // Branch based on order value
    val branches = orders.branch(
        { _, order -> order.totalAmount > BigDecimal("5000") },  // Premium
        { _, order -> order.totalAmount > BigDecimal("1000") },  // Standard
        { _, _ -> true }  // Basic
    )
    
    branches[0].to("orders.premium")
    branches[1].to("orders.standard")
    branches[2].to("orders.basic")
}
```

## Aggregations

### Count Aggregation

```kotlin
fun countOrdersByCustomer() {
    val builder = StreamsBuilder()
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    
    // Group by customer ID and count
    val orderCounts: KTable<String, Long> = orders
        .groupBy { _, order -> order.customerId }
        .count()
    
    // Write to output topic
    orderCounts.toStream().to("analytics.order-counts-by-customer")
}
```

### Sum Aggregation

```kotlin
fun sumRevenueByCustomer() {
    val builder = StreamsBuilder()
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    
    // Group by customer and sum total amounts
    val revenue: KTable<String, BigDecimal> = orders
        .groupBy { _, order -> order.customerId }
        .aggregate(
            { BigDecimal.ZERO },  // Initializer
            { _, order, total -> total + order.totalAmount }  // Aggregator
        )
    
    revenue.toStream().to("analytics.revenue-by-customer")
}
```

### Windowed Aggregations

```kotlin
import org.apache.kafka.streams.kstream.TimeWindows
import java.time.Duration

fun windowedAggregation() {
    val builder = StreamsBuilder()
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    
    // Count orders per customer in 1-hour windows
    val windowedCounts = orders
        .groupBy { _, order -> order.customerId }
        .windowedBy(TimeWindows.ofSizeWithNoGrace(Duration.ofHours(1)))
        .count()
    
    // Convert windowed KTable to stream
    windowedCounts.toStream().to("analytics.hourly-order-counts")
}
```

## Joins

### Stream-Stream Join

```kotlin
fun joinOrdersAndPayments() {
    val builder = StreamsBuilder()
    
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    val payments: KStream<String, Payment> = builder.stream("payments.payment.processed")
    
    // Join within 5-minute window
    val joined = orders.join(
        payments,
        { order, payment ->
            OrderWithPayment(
                orderId = order.orderId,
                customerId = order.customerId,
                totalAmount = order.totalAmount,
                paymentId = payment.paymentId,
                paymentStatus = payment.status
            )
        },
        JoinWindows.ofTimeDifferenceWithNoGrace(Duration.ofMinutes(5))
    )
    
    joined.to("orders.order-with-payment")
}
```

### Stream-Table Join

```kotlin
fun enrichOrdersWithCustomerData() {
    val builder = StreamsBuilder()
    
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    val customers: KTable<String, Customer> = builder.table("customers.customer.updated")
    
    // Enrich orders with customer data
    val enrichedOrders = orders.join(
        customers,
        { order, customer ->
            EnrichedOrder(
                order = order,
                customerName = customer.name,
                customerEmail = customer.email,
                customerTier = customer.tier
            )
        }
    )
    
    enrichedOrders.to("orders.enriched-orders")
}
```

### Stream-GlobalTable Join

```kotlin
fun enrichWithProductCatalog() {
    val builder = StreamsBuilder()
    
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    val products: GlobalKTable<String, Product> = builder.globalTable("products.product.updated")
    
    // Enrich each order item with product details
    val enrichedOrders = orders.mapValues { order ->
        val enrichedItems = order.items.map { item ->
            val product = products.get(item.productId)
            EnrichedOrderItem(
                item = item,
                productName = product?.name,
                productCategory = product?.category
            )
        }
        order.copy(items = enrichedItems)
    }
    
    enrichedOrders.to("orders.enriched-with-products")
}
```

## Stateful Processing

### Custom State Store

```kotlin
fun trackOrderStatus() {
    val builder = StreamsBuilder()
    
    // Create state store
    val storeBuilder = Stores.keyValueStoreBuilder(
        Stores.persistentKeyValueStore("order-status-store"),
        Serdes.String(),
        JsonSerde<OrderStatus>()
    )
    builder.addStateStore(storeBuilder)
    
    val orderEvents: KStream<String, OrderEvent> = builder.stream("orders.order-events")
    
    // Process with state
    val statusUpdates = orderEvents.transform(
        {
            object : Transformer<String, OrderEvent, KeyValue<String, OrderStatusUpdate>> {
                private lateinit var stateStore: KeyValueStore<String, OrderStatus>
                
                override fun init(context: ProcessorContext) {
                    stateStore = context.getStateStore("order-status-store")
                }
                
                override fun transform(key: String, event: OrderEvent): KeyValue<String, OrderStatusUpdate>? {
                    val currentStatus = stateStore.get(key)
                    val newStatus = calculateNewStatus(currentStatus, event)
                    
                    stateStore.put(key, newStatus)
                    
                    return KeyValue(key, OrderStatusUpdate(
                        orderId = key,
                        previousStatus = currentStatus,
                        newStatus = newStatus,
                        event = event
                    ))
                }
                
                override fun close() {}
            }
        },
        "order-status-store"
    )
    
    statusUpdates.to("orders.status-updates")
}
```

## Error Handling

### Exception Handling

```kotlin
fun streamWithErrorHandling() {
    val props = Properties().apply {
        put(StreamsConfig.APPLICATION_ID_CONFIG, "order-processor")
        put(StreamsConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
        
        // Deserialization error handler
        put(StreamsConfig.DEFAULT_DESERIALIZATION_EXCEPTION_HANDLER_CLASS_CONFIG,
            LogAndContinueExceptionHandler::class.java)
        
        // Production error handler
        put(StreamsConfig.DEFAULT_PRODUCTION_EXCEPTION_HANDLER_CLASS_CONFIG,
            DefaultProductionExceptionHandler::class.java)
    }
    
    val builder = StreamsBuilder()
    val orders: KStream<String, Order> = builder.stream("orders.order.created")
    
    // Process with try-catch
    val processed = orders.mapValues { order ->
        try {
            processOrder(order)
        } catch (e: Exception) {
            logger.error("Failed to process order ${order.orderId}", e)
            // Send to DLQ
            sendToDLQ(order, e)
            null
        }
    }.filterNot { _, value -> value == null }
    
    processed.to("orders.processed")
}
```

## Testing Kafka Streams

### Topology Test Driver

```kotlin
import org.apache.kafka.streams.TopologyTestDriver
import org.apache.kafka.streams.test.TestRecord
import org.junit.jupiter.api.Test

class OrderProcessorTest {
    
    @Test
    fun `should filter high-value orders`() {
        val builder = StreamsBuilder()
        val orders: KStream<String, Order> = builder.stream("orders.order.created")
        
        orders
            .filter { _, order -> order.totalAmount > BigDecimal("1000") }
            .to("orders.high-value")
        
        val topology = builder.build()
        val testDriver = TopologyTestDriver(topology, streamsConfig())
        
        val inputTopic = testDriver.createInputTopic(
            "orders.order.created",
            StringSerializer(),
            JsonSerializer<Order>()
        )
        
        val outputTopic = testDriver.createOutputTopic(
            "orders.high-value",
            StringDeserializer(),
            JsonDeserializer(Order::class.java)
        )
        
        // Send test data
        inputTopic.pipeInput("order-1", Order(orderId = "order-1", totalAmount = BigDecimal("500")))
        inputTopic.pipeInput("order-2", Order(orderId = "order-2", totalAmount = BigDecimal("1500")))
        
        // Verify output
        val output = outputTopic.readKeyValuesToList()
        assertEquals(1, output.size)
        assertEquals("order-2", output[0].key)
        assertEquals(BigDecimal("1500"), output[0].value.totalAmount)
        
        testDriver.close()
    }
}
```

## Best Practices

1. **Use appropriate serdes**: Choose efficient serialization
2. **Handle late data**: Configure grace periods for windows
3. **Monitor lag**: Track stream processing lag
4. **Scale horizontally**: Add instances for parallelism
5. **Use state stores wisely**: Persistent vs in-memory
6. **Test thoroughly**: Use TopologyTestDriver
7. **Handle errors gracefully**: Implement DLQ pattern
8. **Optimize joins**: Use GlobalKTable for small reference data
9. **Configure retention**: Set appropriate changelog retention
10. **Monitor metrics**: Track processing rate, latency, errors

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Event Schema Design](./event-schema-design.md)
- [CQRS with Kafka](./cqrs-kafka.md)
- [Kafka Monitoring](./kafka-monitoring.md)
