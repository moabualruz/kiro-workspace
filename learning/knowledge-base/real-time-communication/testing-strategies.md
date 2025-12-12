# Testing Strategies for Real-Time Communication

This guide covers testing WebSocket, WebRTC, gRPC, and MQTT applications using Testcontainers and other testing frameworks.

## Unit Testing

### WebSocket Message Handler Tests

```kotlin
// ChatControllerTest.kt
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.BeforeEach
import org.mockito.Mock
import org.mockito.MockitoAnnotations
import org.springframework.messaging.simp.SimpMessagingTemplate
import org.springframework.messaging.simp.SimpMessageHeaderAccessor
import kotlin.test.assertEquals

class ChatControllerTest {
    
    @Mock
    private lateinit var messagingTemplate: SimpMessagingTemplate
    
    private lateinit var controller: ChatController
    
    @BeforeEach
    fun setup() {
        MockitoAnnotations.openMocks(this)
        controller = ChatController(messagingTemplate)
    }
    
    @Test
    fun testSendMessage() {
        val message = ChatMessage(
            sender = "user1",
            content = "Hello",
            timestamp = System.currentTimeMillis()
        )
        
        val headerAccessor = SimpMessageHeaderAccessor.create()
        headerAccessor.sessionAttributes = mutableMapOf("username" to "user1")
        
        val result = controller.sendMessage(message, headerAccessor)
        
        assertEquals("user1", result.sender)
        assertEquals("Hello", result.content)
    }
}
```

---

## Integration Testing with Testcontainers

### WebSocket Integration Tests

```kotlin
// WebSocketIntegrationTest.kt
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.BeforeAll
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.boot.test.web.server.LocalServerPort
import org.springframework.messaging.converter.StringMessageConverter
import org.springframework.messaging.simp.stomp.StompFrameHandler
import org.springframework.messaging.simp.stomp.StompHeaders
import org.springframework.messaging.simp.stomp.StompSession
import org.springframework.messaging.simp.stomp.StompSessionHandlerAdapter
import org.springframework.test.context.testcontainers.Testcontainers
import org.springframework.web.socket.client.standard.StandardWebSocketClient
import org.springframework.web.socket.messaging.WebSocketStompClient
import org.testcontainers.containers.GenericContainer
import java.lang.reflect.Type
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
@Testcontainers
class WebSocketIntegrationTest {
    
    @LocalServerPort
    private var port: Int = 0
    
    private lateinit var stompClient: WebSocketStompClient
    private lateinit var session: StompSession
    
    @BeforeAll
    fun setup() {
        stompClient = WebSocketStompClient(StandardWebSocketClient())
        stompClient.messageConverter = StringMessageConverter()
    }
    
    @Test
    fun testWebSocketConnection() {
        val url = "ws://localhost:$port/ws"
        val future = CompletableFuture<StompSession>()
        
        stompClient.connect(url, object : StompSessionHandlerAdapter() {
            override fun afterConnected(session: StompSession, connectedHeaders: StompHeaders) {
                future.complete(session)
            }
        })
        
        session = future.get(5, TimeUnit.SECONDS)
        assert(session.isConnected)
    }
    
    @Test
    fun testMessageExchange() {
        val url = "ws://localhost:$port/ws"
        val messageReceived = CompletableFuture<String>()
        
        stompClient.connect(url, object : StompSessionHandlerAdapter() {
            override fun afterConnected(session: StompSession, connectedHeaders: StompHeaders) {
                session.subscribe("/topic/public", object : StompFrameHandler {
                    override fun getPayloadType(headers: StompHeaders): Type = String::class.java
                    
                    override fun handleFrame(headers: StompHeaders, payload: Any) {
                        messageReceived.complete(payload as String)
                    }
                })
                
                session.send("/app/chat.sendMessage", "Hello")
            }
        }).get(5, TimeUnit.SECONDS)
        
        val received = messageReceived.get(5, TimeUnit.SECONDS)
        assert(received.contains("Hello"))
    }
}
```

### MQTT Integration Tests with Testcontainers

```kotlin
// MqttIntegrationTest.kt
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.BeforeAll
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.test.context.testcontainers.Testcontainers
import org.testcontainers.containers.GenericContainer
import org.testcontainers.junit.jupiter.Container
import org.testcontainers.junit.jupiter.Testcontainers
import org.eclipse.paho.client.mqttv3.MqttClient
import org.eclipse.paho.client.mqttv3.MqttConnectOptions
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

@SpringBootTest
@Testcontainers
class MqttIntegrationTest {
    
    companion object {
        @Container
        val mosquitto = GenericContainer("eclipse-mosquitto:latest")
            .withExposedPorts(1883)
    }
    
    private lateinit var client: MqttClient
    
    @BeforeAll
    fun setup() {
        val brokerUrl = "tcp://${mosquitto.host}:${mosquitto.getMappedPort(1883)}"
        client = MqttClient(brokerUrl, "test-client")
        
        val options = MqttConnectOptions()
        options.isCleanSession = true
        client.connect(options)
    }
    
    @Test
    fun testPublishAndSubscribe() {
        val latch = CountDownLatch(1)
        var receivedMessage: String? = null
        
        client.setCallback(object : org.eclipse.paho.client.mqttv3.MqttCallback {
            override fun connectionLost(cause: Throwable?) {}
            
            override fun messageArrived(topic: String?, message: org.eclipse.paho.client.mqttv3.MqttMessage?) {
                receivedMessage = String(message?.payload ?: byteArrayOf())
                latch.countDown()
            }
            
            override fun deliveryComplete(token: org.eclipse.paho.client.mqttv3.IMqttDeliveryToken?) {}
        })
        
        client.subscribe("test/topic")
        client.publish("test/topic", "Hello MQTT".toByteArray(), 1, false)
        
        assert(latch.await(5, TimeUnit.SECONDS))
        assert(receivedMessage == "Hello MQTT")
    }
}
```

---

## Load Testing

### WebSocket Load Testing with Gatling

```kotlin
// WebSocketLoadTest.kt
import io.gatling.javaapi.core.*
import io.gatling.javaapi.core.CoreDsl.*
import io.gatling.javaapi.ws.WsDsl.*
import java.time.Duration

class WebSocketLoadTest : Simulation() {
    
    private val wsProtocol = ws("ws://localhost:8080")
        .baseUrl("ws://localhost:8080")
        .reconnect()
        .maxReconnects(5)
    
    private val scn = scenario("WebSocket Load Test")
        .exec(
            ws("Connect")
                .connect("/ws")
        )
        .pause(Duration.ofSeconds(1))
        .repeat(100).on(
            exec(
                ws("Send Message")
                    .send("""{"type":"CHAT","content":"Hello"}""")
            )
            .pause(Duration.ofMillis(100))
        )
        .exec(
            ws("Close")
                .close()
        )
    
    init {
        setUp(
            scn.injectOpen(
                rampUsers(100).during(Duration.ofSeconds(10)),
                constantUsersPerSec(50.0).during(Duration.ofSeconds(60))
            )
        ).protocols(wsProtocol)
    }
}
```

---

## Contract Testing

### Pact Contract Tests

```kotlin
// WebSocketContractTest.kt
import au.com.dius.pact.consumer.dsl.PactBuilder
import au.com.dius.pact.consumer.junit5.PactConsumerTestExt
import au.com.dius.pact.core.model.RequestResponsePact
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.extension.ExtendWith

@ExtendWith(PactConsumerTestExt::class)
class WebSocketContractTest {
    
    @Test
    fun testChatMessageContract(mockServer: MockServer) {
        val pact = PactBuilder()
            .consumer("WebSocketClient")
            .provider("WebSocketServer")
            .uponReceiving("a chat message")
            .path("/ws")
            .method("GET")
            .willRespondWith()
            .status(101)
            .toPact()
        
        // Test implementation
    }
}
```

---

## End-to-End Testing

### E2E WebSocket Tests

```kotlin
// E2EWebSocketTest.kt
import org.junit.jupiter.api.Test
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.boot.test.web.server.LocalServerPort
import org.springframework.messaging.simp.stomp.StompSession
import org.springframework.web.socket.client.standard.StandardWebSocketClient
import org.springframework.web.socket.messaging.WebSocketStompClient
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
class E2EWebSocketTest {
    
    @LocalServerPort
    private var port: Int = 0
    
    @Test
    fun testFullChatFlow() {
        val client1 = createStompClient()
        val client2 = createStompClient()
        
        val session1 = connectClient(client1, port)
        val session2 = connectClient(client2, port)
        
        val messageReceived = CompletableFuture<String>()
        
        // Client 2 subscribes to messages
        session2.subscribe("/topic/public") { headers, payload ->
            messageReceived.complete(payload as String)
        }
        
        // Client 1 sends message
        session1.send("/app/chat.sendMessage", ChatMessage(
            sender = "user1",
            content = "Hello from user1"
        ))
        
        val received = messageReceived.get(5, TimeUnit.SECONDS)
        assert(received.contains("Hello from user1"))
    }
    
    private fun createStompClient(): WebSocketStompClient {
        return WebSocketStompClient(StandardWebSocketClient())
    }
    
    private fun connectClient(client: WebSocketStompClient, port: Int): StompSession {
        val future = CompletableFuture<StompSession>()
        client.connect("ws://localhost:$port/ws") { session, headers ->
            future.complete(session)
        }
        return future.get(5, TimeUnit.SECONDS)
    }
}
```

---

## Performance Testing

### Latency Measurement

```kotlin
// LatencyTest.kt
import org.junit.jupiter.api.Test
import kotlin.test.assertTrue

class LatencyTest {
    
    @Test
    fun testMessageLatency() {
        val latencies = mutableListOf<Long>()
        
        repeat(100) {
            val startTime = System.currentTimeMillis()
            
            // Send and receive message
            sendAndReceiveMessage()
            
            val latency = System.currentTimeMillis() - startTime
            latencies.add(latency)
        }
        
        val p95 = latencies.sorted()[95]
        val p99 = latencies.sorted()[99]
        
        println("P95 latency: ${p95}ms")
        println("P99 latency: ${p99}ms")
        
        assertTrue(p95 < 100, "P95 latency should be < 100ms")
        assertTrue(p99 < 200, "P99 latency should be < 200ms")
    }
    
    private fun sendAndReceiveMessage() {
        // Implementation
    }
}
```

---

## Best Practices

1. **Unit Test Handlers**: Test message handlers in isolation
2. **Integration Test with Testcontainers**: Use real services
3. **Load Test**: Verify performance under load
4. **Contract Test**: Ensure API compatibility
5. **E2E Test**: Test full user flows
6. **Performance Test**: Measure latency and throughput
7. **Security Test**: Verify authentication and authorization
8. **Chaos Test**: Test resilience to failures

---

## Related Guides

- [WebSocket Patterns](./websocket-patterns.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)

---

**Last Updated**: November 2025
**Research Sources**:

- Testcontainers Documentation
- Gatling Load Testing
- Pact Contract Testing
- Spring Testing Documentation
