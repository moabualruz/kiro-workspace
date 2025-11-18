# MQTT Patterns and IoT Communication

This guide covers MQTT protocol patterns, QoS levels, topic design, broker clustering, and integration with Spring Boot for IoT applications.

## MQTT Fundamentals

### What is MQTT?

MQTT (Message Queuing Telemetry Transport) is a lightweight publish-subscribe protocol designed for IoT and mobile applications.

**Key Characteristics**:

- Lightweight (minimal overhead)
- Publish-subscribe model
- QoS levels (0, 1, 2)
- Topic-based routing
- Broker-based architecture
- Stateless (easy to scale)

### MQTT Connection Flow

```
1. Client connects to broker
   CONNECT packet

2. Broker acknowledges
   CONNACK packet

3. Client publishes/subscribes
   PUBLISH/SUBSCRIBE packets

4. Broker routes messages
   PUBLISH packets to subscribers

5. Client disconnects
   DISCONNECT packet
```

---

## QoS Levels

### QoS 0: At Most Once

Fire-and-forget delivery. Message may be lost.

```
Publisher ──PUBLISH──> Broker ──PUBLISH──> Subscriber
```

**Use Cases**:

- Sensor readings (non-critical)
- Stock tickers
- Weather updates

**Pros**: Lowest overhead, fastest
**Cons**: No guarantee of delivery

### QoS 1: At Least Once

Message guaranteed to arrive at least once. May be duplicated.

```
Publisher ──PUBLISH──> Broker ──PUBLISH──> Subscriber
             (retry)    (store)    (retry)
```

**Use Cases**:

- Important notifications
- Order confirmations
- Alerts

**Pros**: Guaranteed delivery
**Cons**: Possible duplicates, higher overhead

### QoS 2: Exactly Once

Message guaranteed to arrive exactly once. Highest overhead.

```
Publisher ──PUBLISH──> Broker ──PUBLISH──> Subscriber
             (store)    (store)    (store)
             ──PUBREC──> ──PUBREC──>
             ──PUBREL──> ──PUBREL──>
             ──PUBCOMP─> ──PUBCOMP─>
```

**Use Cases**:

- Financial transactions
- Critical commands
- Billing events

**Pros**: Exactly-once delivery
**Cons**: Highest overhead, slowest

---

## Topic Design

### Topic Naming Conventions

```
// Hierarchical structure
device/{deviceId}/sensor/{sensorType}/data
device/{deviceId}/status
device/{deviceId}/command

// Examples
device/sensor-001/sensor/temperature/data
device/sensor-001/sensor/humidity/data
device/sensor-001/status
device/sensor-001/command

// Multi-tenant topics
tenant/{tenantId}/device/{deviceId}/data
tenant/{tenantId}/alerts
tenant/{tenantId}/commands
```

### Topic Wildcards

```
// Single-level wildcard (+)
device/+/status          // Matches device/001/status, device/002/status
device/+/sensor/+/data   // Matches device/001/sensor/temp/data

// Multi-level wildcard (#)
device/001/#             // Matches all topics under device/001
tenant/acme/#            // Matches all topics under tenant/acme

// System topics ($SYS)
$SYS/broker/clients/connected
$SYS/broker/messages/received
$SYS/broker/uptime
```

---

## Spring Boot MQTT Integration

### MQTT Configuration

```kotlin
// MqttConfig.kt
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration
import org.springframework.integration.annotation.ServiceActivator
import org.springframework.integration.channel.DirectChannel
import org.springframework.integration.core.MessageProducer
import org.springframework.integration.mqtt.core.DefaultMqttPahoClientFactory
import org.springframework.integration.mqtt.core.MqttPahoClientFactory
import org.springframework.integration.mqtt.inbound.MqttPahoMessageDrivenChannelAdapter
import org.springframework.integration.mqtt.support.DefaultPahoMessageConverter
import org.springframework.messaging.MessageChannel
import org.springframework.messaging.MessageHandler

@Configuration
class MqttConfig {
    
    @Bean
    fun mqttClientFactory(): MqttPahoClientFactory {
        val factory = DefaultMqttPahoClientFactory()
        val options = org.eclipse.paho.client.mqttv3.MqttConnectOptions()
        options.serverURIs = arrayOf("tcp://localhost:1883")
        options.isCleanSession = true
        options.isAutomaticReconnect = true
        factory.connectionOptions = options
        return factory
    }
    
    @Bean
    fun mqttInputChannel(): MessageChannel {
        return DirectChannel()
    }
    
    @Bean
    fun inbound(mqttClientFactory: MqttPahoClientFactory): MessageProducer {
        val adapter = MqttPahoMessageDrivenChannelAdapter(
            "tcp://localhost:1883",
            "spring-boot-client",
            mqttClientFactory,
            "device/+/sensor/+/data",
            "device/+/status"
        )
        adapter.setCompletionTimeout(5000)
        adapter.setConverter(DefaultPahoMessageConverter())
        adapter.setQos(1)
        adapter.outputChannel = mqttInputChannel()
        return adapter
    }
    
    @Bean
    @ServiceActivator(inputChannel = "mqttInputChannel")
    fun mqttMessageHandler(): MessageHandler {
        return MessageHandler { message ->
            println("Received: ${message.payload}")
        }
    }
}
```

### MQTT Publisher

```kotlin
// MqttPublisher.kt
import org.springframework.integration.mqtt.support.MqttHeaders
import org.springframework.messaging.Message
import org.springframework.messaging.support.MessageBuilder
import org.springframework.stereotype.Service
import org.springframework.integration.core.MessagingTemplate

@Service
class MqttPublisher(
    private val messagingTemplate: MessagingTemplate
) {
    
    fun publishSensorData(
        deviceId: String,
        sensorType: String,
        value: Double,
        qos: Int = 1
    ) {
        val topic = "device/$deviceId/sensor/$sensorType/data"
        val payload = """{"value": $value, "timestamp": ${System.currentTimeMillis()}}"""
        
        val message: Message<String> = MessageBuilder
            .withPayload(payload)
            .setHeader(MqttHeaders.TOPIC, topic)
            .setHeader(MqttHeaders.QOS, qos)
            .build()
        
        messagingTemplate.send("mqttOutboundChannel", message)
    }
    
    fun publishDeviceStatus(deviceId: String, status: String) {
        val topic = "device/$deviceId/status"
        
        val message: Message<String> = MessageBuilder
            .withPayload(status)
            .setHeader(MqttHeaders.TOPIC, topic)
            .setHeader(MqttHeaders.QOS, 1)
            .build()
        
        messagingTemplate.send("mqttOutboundChannel", message)
    }
}
```

### MQTT Subscriber

```kotlin
// MqttSubscriber.kt
import org.springframework.integration.annotation.ServiceActivator
import org.springframework.messaging.Message
import org.springframework.stereotype.Service
import com.fasterxml.jackson.databind.ObjectMapper

@Service
class MqttSubscriber(
    private val objectMapper: ObjectMapper
) {
    
    @ServiceActivator(inputChannel = "mqttInputChannel")
    fun handleMessage(message: Message<*>) {
        val topic = message.headers["mqtt_receivedTopic"] as? String
        val payload = message.payload as? String
        
        println("Topic: $topic")
        println("Payload: $payload")
        
        when {
            topic?.contains("sensor") == true -> handleSensorData(topic, payload)
            topic?.contains("status") == true -> handleDeviceStatus(topic, payload)
            topic?.contains("command") == true -> handleCommand(topic, payload)
        }
    }
    
    private fun handleSensorData(topic: String, payload: String?) {
        val data = objectMapper.readTree(payload)
        val value = data.get("value").asDouble()
        val timestamp = data.get("timestamp").asLong()
        
        println("Sensor data: value=$value, timestamp=$timestamp")
    }
    
    private fun handleDeviceStatus(topic: String, payload: String?) {
        println("Device status: $payload")
    }
    
    private fun handleCommand(topic: String, payload: String?) {
        println("Command: $payload")
    }
}
```

---

## MQTT Broker Clustering

### Broker Bridge Configuration

```yaml
# mosquitto.conf
# Broker 1
listener 1883
protocol mqtt

# Bridge to Broker 2
connection bridge_to_broker2
address broker2.example.com:1883
topic # both 2 "" ""
cleansession true
```

### Multi-Tenant Topic Isolation

```kotlin
// MultiTenantMqttConfig.kt
@Configuration
class MultiTenantMqttConfig {
    
    @Bean
    fun tenantMqttAdapter(
        @Value("\${mqtt.broker.url}") brokerUrl: String,
        @Value("\${mqtt.client.id}") clientId: String
    ): MqttPahoMessageDrivenChannelAdapter {
        
        val factory = DefaultMqttPahoClientFactory()
        val options = MqttConnectOptions()
        options.serverURIs = arrayOf(brokerUrl)
        options.isAutomaticReconnect = true
        factory.connectionOptions = options
        
        // Subscribe to tenant-specific topics
        val adapter = MqttPahoMessageDrivenChannelAdapter(
            brokerUrl,
            clientId,
            factory,
            "tenant/+/device/+/data",
            "tenant/+/alerts",
            "tenant/+/commands"
        )
        
        adapter.setQos(1)
        return adapter
    }
}
```

---

## Flutter MQTT Client

### MQTT Connection

```dart
// mqtt_service.dart
import 'package:mqtt_client/mqtt_client.dart';
import 'package:mqtt_client/mqtt_server_client.dart';

class MqttService {
  late MqttServerClient _client;
  final String _broker;
  final int _port;
  final String _clientId;
  
  MqttService({
    required String broker,
    int port = 1883,
    required String clientId,
  })  : _broker = broker,
        _port = port,
        _clientId = clientId;
  
  Future<void> connect() async {
    _client = MqttServerClient(_broker, _clientId);
    _client.port = _port;
    _client.keepAlivePeriod = 60;
    _client.onConnected = _onConnected;
    _client.onDisconnected = _onDisconnected;
    _client.onSubscribed = _onSubscribed;
    
    try {
      await _client.connect();
    } catch (e) {
      print('Connection error: $e');
      _client.disconnect();
      rethrow;
    }
  }
  
  void subscribe(String topic, int qos) {
    _client.subscribe(topic, MqttQos.values[qos]);
  }
  
  void publish(String topic, String message, int qos) {
    final builder = MqttClientPayloadBuilder();
    builder.addString(message);
    
    _client.publishMessage(
      topic,
      MqttQos.values[qos],
      builder.payload!,
    );
  }
  
  void _onConnected() {
    print('Connected to MQTT broker');
  }
  
  void _onDisconnected() {
    print('Disconnected from MQTT broker');
  }
  
  void _onSubscribed(String topic) {
    print('Subscribed to $topic');
  }
  
  void disconnect() {
    _client.disconnect();
  }
}
```

### Message Handling

```dart
// mqtt_message_handler.dart
class MqttMessageHandler {
  final MqttService mqttService;
  final Function(String, String) onMessageReceived;
  
  MqttMessageHandler({
    required this.mqttService,
    required this.onMessageReceived,
  });
  
  void setupListeners() {
    mqttService._client.updates!.listen((List<MqttReceivedMessage<MqttMessage>> c) {
      for (final recMess in c) {
        final recTopic = recMess.topic;
        final recPayload = recMess.payload as MqttPublishMessage;
        final pt = MqttPublishPayload.bytesToStringAsUTF8(recPayload.payload.message);
        
        print('Received on $recTopic: $pt');
        onMessageReceived(recTopic, pt);
      }
    });
  }
}
```

---

## Performance Optimization

### Connection Pooling

```kotlin
// MqttConnectionPool.kt
import java.util.concurrent.ConcurrentHashMap

class MqttConnectionPool(
    private val brokerUrl: String,
    private val poolSize: Int = 5
) {
    
    private val connections = mutableListOf<MqttClient>()
    private var currentIndex = 0
    
    init {
        repeat(poolSize) {
            val client = MqttClient(brokerUrl, "client-$it")
            client.connect()
            connections.add(client)
        }
    }
    
    fun getConnection(): MqttClient {
        val connection = connections[currentIndex]
        currentIndex = (currentIndex + 1) % poolSize
        return connection
    }
    
    fun shutdown() {
        connections.forEach { it.disconnect() }
    }
}
```

### Message Batching

```kotlin
// BatchedMqttPublisher.kt
import kotlinx.coroutines.*
import java.util.concurrent.LinkedBlockingQueue

class BatchedMqttPublisher(
    private val mqttClient: MqttClient,
    private val batchSize: Int = 100,
    private val batchTimeoutMs: Long = 1000
) {
    
    private val queue = LinkedBlockingQueue<PublishMessage>()
    private val job = GlobalScope.launch {
        while (isActive) {
            val batch = mutableListOf<PublishMessage>()
            
            // Collect messages for batch
            queue.drainTo(batch, batchSize)
            
            if (batch.isNotEmpty()) {
                batch.forEach { msg ->
                    mqttClient.publish(msg.topic, msg.payload, msg.qos)
                }
            }
            
            delay(batchTimeoutMs)
        }
    }
    
    fun publish(topic: String, payload: String, qos: Int = 1) {
        queue.offer(PublishMessage(topic, payload, qos))
    }
    
    fun shutdown() {
        job.cancel()
    }
}

data class PublishMessage(
    val topic: String,
    val payload: String,
    val qos: Int
)
```

---

## Best Practices

1. **Choose Appropriate QoS**: Match QoS to use case requirements
2. **Design Topics Hierarchically**: Use clear naming conventions
3. **Implement Reconnection**: Handle broker disconnections
4. **Monitor Broker Health**: Track connection metrics
5. **Use Broker Clustering**: For high availability
6. **Implement Backpressure**: Handle message bursts
7. **Secure Connections**: Use TLS and authentication
8. **Batch Messages**: For high-throughput scenarios

---

## Related Guides

- [Protocol Comparison](./protocol-comparison.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)
- [Observability & Metrics](./observability-metrics.md)

---

**Last Updated**: November 2025
**Research Sources**:

- MQTT.org Specification
- HiveMQ MQTT Essentials
- EMQX Documentation
- Spring Integration MQTT
