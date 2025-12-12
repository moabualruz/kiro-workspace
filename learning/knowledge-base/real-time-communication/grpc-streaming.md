# gRPC Bidirectional Streaming and Reactive Patterns

This guide covers gRPC streaming patterns, reactive gRPC with Spring WebFlux, flow control, and high-performance communication for microservices.

## gRPC Fundamentals

### What is gRPC?

gRPC is a high-performance RPC framework using HTTP/2 and Protocol Buffers. It supports bidirectional streaming with built-in flow control.

**Key Characteristics**:

- Binary protocol (Protocol Buffers)
- HTTP/2 multiplexing
- Bidirectional streaming
- Built-in flow control
- Very low latency (10-30ms typical)
- Strongly typed

### gRPC Streaming Types

| Type | Client | Server | Use Case |
|------|--------|--------|----------|
| Unary | Single | Single | Request-response |
| Server Streaming | Single | Stream | Server pushes data |
| Client Streaming | Stream | Single | Client uploads data |
| Bidirectional | Stream | Stream | Real-time communication |

---

## Protocol Buffer Definition

### Bidirectional Streaming Service

```protobuf
// chat.proto
syntax = "proto3";

package com.example.chat;

service ChatService {
  rpc Chat(stream ChatMessage) returns (stream ChatMessage);
}

message ChatMessage {
  string sender = 1;
  string content = 2;
  int64 timestamp = 3;
  string tenant_id = 4;
}
```

### Server Streaming Service

```protobuf
// stream.proto
syntax = "proto3";

package com.example.stream;

service DataStreamService {
  rpc StreamData(StreamRequest) returns (stream DataPoint);
}

message StreamRequest {
  string stream_id = 1;
  int32 batch_size = 2;
}

message DataPoint {
  string id = 1;
  double value = 2;
  int64 timestamp = 3;
}
```

---

## Spring Boot gRPC Implementation

### Bidirectional Streaming Service

```kotlin
// ChatServiceImpl.kt
import io.grpc.stub.StreamObserver
import com.example.chat.ChatServiceGrpc
import com.example.chat.ChatMessage
import kotlinx.coroutines.*
import java.util.concurrent.ConcurrentHashMap

@GrpcService
class ChatServiceImpl : ChatServiceGrpc.ChatServiceImplBase() {
    
    private val activeStreams = ConcurrentHashMap<String, StreamObserver<ChatMessage>>()
    
    override fun chat(responseObserver: StreamObserver<ChatMessage>) {
        object : StreamObserver<ChatMessage> {
            override fun onNext(message: ChatMessage) {
                println("Received from ${message.sender}: ${message.content}")
                
                // Broadcast to all connected clients
                activeStreams.forEach { (_, observer) ->
                    observer.onNext(message)
                }
            }
            
            override fun onError(t: Throwable) {
                println("Error: ${t.message}")
                responseObserver.onError(t)
            }
            
            override fun onCompleted() {
                println("Stream completed")
                responseObserver.onCompleted()
            }
        }.also {
            val streamId = UUID.randomUUID().toString()
            activeStreams[streamId] = responseObserver
            
            // Clean up on disconnect
            responseObserver.onNext(
                ChatMessage.newBuilder()
                    .setSender("SYSTEM")
                    .setContent("User joined")
                    .setTimestamp(System.currentTimeMillis())
                    .build()
            )
        }
    }
}
```

### Server Streaming Service

```kotlin
// DataStreamServiceImpl.kt
import io.grpc.stub.StreamObserver
import com.example.stream.DataStreamServiceGrpc
import com.example.stream.StreamRequest
import com.example.stream.DataPoint
import kotlinx.coroutines.*

@GrpcService
class DataStreamServiceImpl : DataStreamServiceGrpc.DataStreamServiceImplBase() {
    
    override fun streamData(
        request: StreamRequest,
        responseObserver: StreamObserver<DataPoint>
    ) {
        GlobalScope.launch {
            try {
                repeat(request.batchSize) { index ->
                    val dataPoint = DataPoint.newBuilder()
                        .setId("${request.streamId}-$index")
                        .setValue(Math.random() * 100)
                        .setTimestamp(System.currentTimeMillis())
                        .build()
                    
                    responseObserver.onNext(dataPoint)
                    delay(100)  // Simulate data generation
                }
                responseObserver.onCompleted()
            } catch (e: Exception) {
                responseObserver.onError(e)
            }
        }
    }
}
```

---

## Reactive gRPC with Spring WebFlux

### Reactive Service Definition

```kotlin
// ReactiveDataStreamService.kt
import reactor.core.publisher.Flux
import reactor.core.publisher.Mono
import com.example.stream.DataPoint
import com.example.stream.StreamRequest

interface ReactiveDataStreamService {
    fun streamData(request: Mono<StreamRequest>): Flux<DataPoint>
    fun bidirectionalStream(requests: Flux<StreamRequest>): Flux<DataPoint>
}
```

### Reactive Implementation

```kotlin
// ReactiveDataStreamServiceImpl.kt
import reactor.core.publisher.Flux
import reactor.core.publisher.Mono
import java.time.Duration

@Service
class ReactiveDataStreamServiceImpl : ReactiveDataStreamService {
    
    override fun streamData(request: Mono<StreamRequest>): Flux<DataPoint> {
        return request.flatMapMany { req ->
            Flux.range(0, req.batchSize)
                .delayElement(Duration.ofMillis(100))
                .map { index ->
                    DataPoint.newBuilder()
                        .setId("${req.streamId}-$index")
                        .setValue(Math.random() * 100)
                        .setTimestamp(System.currentTimeMillis())
                        .build()
                }
        }
    }
    
    override fun bidirectionalStream(requests: Flux<StreamRequest>): Flux<DataPoint> {
        return requests
            .flatMap { request ->
                Flux.range(0, request.batchSize)
                    .map { index ->
                        DataPoint.newBuilder()
                            .setId("${request.streamId}-$index")
                            .setValue(Math.random() * 100)
                            .setTimestamp(System.currentTimeMillis())
                            .build()
                    }
            }
    }
}
```

---

## Flow Control

### Backpressure Handling

```kotlin
// BackpressureAwareService.kt
import io.grpc.stub.StreamObserver
import java.util.concurrent.LinkedBlockingQueue

class BackpressureAwareService : StreamObserver<DataPoint> {
    
    private val queue = LinkedBlockingQueue<DataPoint>(100)  // Buffer size
    private var isReady = true
    
    override fun onNext(value: DataPoint) {
        if (isReady) {
            try {
                queue.put(value)
            } catch (e: InterruptedException) {
                Thread.currentThread().interrupt()
            }
        }
    }
    
    override fun onError(t: Throwable) {
        println("Error: ${t.message}")
    }
    
    override fun onCompleted() {
        println("Stream completed")
    }
    
    fun processWithBackpressure() {
        while (!queue.isEmpty()) {
            val item = queue.poll()
            if (item != null) {
                // Process item
                println("Processing: ${item.id}")
            }
            
            // Check if queue is getting full
            if (queue.size > 80) {
                isReady = false
            } else if (queue.size < 20) {
                isReady = true
            }
        }
    }
}
```

### Reactive Backpressure

```kotlin
// ReactiveBackpressure.kt
import reactor.core.publisher.Flux
import java.time.Duration

fun demonstrateBackpressure() {
    Flux.range(1, 1000)
        .delayElement(Duration.ofMillis(10))
        .onBackpressureBuffer(100)  // Buffer up to 100 items
        .subscribe(
            { item -> println("Processing: $item") },
            { error -> println("Error: ${error.message}") },
            { println("Completed") },
            { subscription ->
                // Request items with backpressure
                subscription.request(10)
            }
        )
}
```

---

## Multi-Tenant gRPC

### Tenant Context Propagation

```kotlin
// TenantContextInterceptor.kt
import io.grpc.*

class TenantContextInterceptor : ServerInterceptor {
    
    companion object {
        val TENANT_ID_KEY = Context.key<String>("tenantId")
    }
    
    override fun <ReqT, RespT> interceptCall(
        call: ServerCall<ReqT, RespT>,
        headers: Metadata,
        next: ServerCallHandler<ReqT, RespT>
    ): ServerCall.Listener<ReqT> {
        val tenantId = headers.get(Metadata.Key.of("x-tenant-id", Metadata.ASCII_STRING_MARSHALLER))
            ?: "default"
        
        val context = Context.current().withValue(TENANT_ID_KEY, tenantId)
        
        return Contexts.interceptCall(context, call, headers, next)
    }
}

// Usage in service
@GrpcService
class TenantAwareChatService : ChatServiceGrpc.ChatServiceImplBase() {
    
    override fun chat(responseObserver: StreamObserver<ChatMessage>) {
        val tenantId = TenantContextInterceptor.TENANT_ID_KEY.get()
        println("Chat service for tenant: $tenantId")
        
        // Handle chat for specific tenant
    }
}
```

---

## gRPC Client Implementation

### Kotlin Client

```kotlin
// GrpcChatClient.kt
import io.grpc.ManagedChannel
import io.grpc.ManagedChannelBuilder
import com.example.chat.ChatServiceGrpc
import com.example.chat.ChatMessage
import io.grpc.stub.StreamObserver
import java.util.concurrent.CountDownLatch

class GrpcChatClient(private val host: String, private val port: Int) {
    
    private val channel: ManagedChannel = ManagedChannelBuilder
        .forAddress(host, port)
        .usePlaintext()
        .build()
    
    private val stub = ChatServiceGrpc.newStub(channel)
    
    fun startChat() {
        val latch = CountDownLatch(1)
        
        val responseObserver = object : StreamObserver<ChatMessage> {
            override fun onNext(message: ChatMessage) {
                println("${message.sender}: ${message.content}")
            }
            
            override fun onError(t: Throwable) {
                println("Error: ${t.message}")
                latch.countDown()
            }
            
            override fun onCompleted() {
                println("Chat completed")
                latch.countDown()
            }
        }
        
        val requestObserver = stub.chat(responseObserver)
        
        // Send messages
        repeat(5) { i ->
            val message = ChatMessage.newBuilder()
                .setSender("Client")
                .setContent("Message $i")
                .setTimestamp(System.currentTimeMillis())
                .build()
            
            requestObserver.onNext(message)
            Thread.sleep(1000)
        }
        
        requestObserver.onCompleted()
        latch.await()
    }
    
    fun shutdown() {
        channel.shutdown()
    }
}
```

### Dart Client

```dart
// grpc_chat_client.dart
import 'package:grpc/grpc.dart';
import 'package:your_app/generated/chat.pb.dart';
import 'package:your_app/generated/chat.pbgrpc.dart';

class GrpcChatClient {
  late ClientChannel _channel;
  late ChatServiceClient _stub;
  
  Future<void> connect(String host, int port) async {
    _channel = ClientChannel(
      host,
      port: port,
      options: ChannelOptions(
        credentials: ChannelCredentials.insecure(),
      ),
    );
    
    _stub = ChatServiceClient(_channel);
  }
  
  Future<void> startChat() async {
    final call = _stub.chat();
    
    // Listen for messages
    call.listen(
      (ChatMessage message) {
        print('${message.sender}: ${message.content}');
      },
      onError: (error) {
        print('Error: $error');
      },
      onDone: () {
        print('Chat completed');
      },
    );
    
    // Send messages
    for (int i = 0; i < 5; i++) {
      final message = ChatMessage()
        ..sender = 'Client'
        ..content = 'Message $i'
        ..timestamp = DateTime.now().millisecondsSinceEpoch;
      
      await call.sendMessage(message);
      await Future.delayed(Duration(seconds: 1));
    }
    
    await call.close();
  }
  
  Future<void> shutdown() async {
    await _channel.shutdown();
  }
}
```

---

## Performance Optimization

### Connection Pooling

```kotlin
// GrpcChannelPool.kt
import io.grpc.ManagedChannel
import io.grpc.ManagedChannelBuilder
import java.util.concurrent.ConcurrentHashMap

class GrpcChannelPool(
    private val host: String,
    private val port: Int,
    private val poolSize: Int = 10
) {
    
    private val channels = mutableListOf<ManagedChannel>()
    private var currentIndex = 0
    
    init {
        repeat(poolSize) {
            channels.add(
                ManagedChannelBuilder
                    .forAddress(host, port)
                    .usePlaintext()
                    .build()
            )
        }
    }
    
    fun getChannel(): ManagedChannel {
        val channel = channels[currentIndex]
        currentIndex = (currentIndex + 1) % poolSize
        return channel
    }
    
    fun shutdown() {
        channels.forEach { it.shutdown() }
    }
}
```

### Compression

```kotlin
// CompressionConfig.kt
import io.grpc.ManagedChannelBuilder
import io.grpc.Compressor
import io.grpc.CompressorRegistry

// Enable compression on client
val channel = ManagedChannelBuilder
    .forAddress("localhost", 50051)
    .usePlaintext()
    .compressorRegistry(CompressorRegistry.getDefaultInstance())
    .build()

// Enable compression on server
val server = ServerBuilder
    .forPort(50051)
    .compressorRegistry(CompressorRegistry.getDefaultInstance())
    .build()
```

---

## Best Practices

1. **Use Bidirectional Streaming**: For real-time communication
2. **Implement Flow Control**: Handle backpressure properly
3. **Monitor Performance**: Track latency and throughput
4. **Use Connection Pooling**: For high-concurrency scenarios
5. **Implement Timeouts**: Prevent hanging connections
6. **Secure Connections**: Use TLS/mTLS
7. **Propagate Context**: Include tenant/user context
8. **Handle Errors**: Implement proper error handling

---

## Related Guides

- [Protocol Comparison](./protocol-comparison.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)
- [Observability & Metrics](./observability-metrics.md)

---

**Last Updated**: November 2025
**Research Sources**:

- gRPC Official Documentation
- gRPC Performance Best Practices
- Reactive gRPC with Spring WebFlux
- Protocol Buffers Documentation
