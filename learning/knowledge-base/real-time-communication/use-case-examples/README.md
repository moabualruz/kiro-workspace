# Real-Time Communication Use Case Examples

This directory contains practical examples of real-time communication implementations for common use cases.

## Use Cases Included

### 1. Chat Application

**Protocol**: WebSocket + STOMP
**Architecture**: Monolith with Redis pub/sub for scaling
**Features**:

- Real-time message delivery
- User presence tracking
- Typing indicators
- Message history
- Multi-tenant support

**Files**:

- `chat-app/` - Complete chat application example

### 2. Video Conferencing

**Protocol**: WebRTC + Signaling Server
**Architecture**: SFU (Selective Forwarding Unit)
**Features**:

- Peer-to-peer audio/video
- Screen sharing
- Recording
- Connection quality monitoring
- Multi-participant support

**Files**:

- `video-conferencing/` - Video conferencing implementation

### 3. IoT Dashboard

**Protocol**: MQTT + WebSocket Bridge
**Architecture**: IoT devices → MQTT Broker → Web Dashboard
**Features**:

- Real-time sensor data
- Device status monitoring
- Alert notifications
- Historical data visualization
- Multi-tenant device management

**Files**:

- `iot-dashboard/` - IoT monitoring dashboard

### 4. Collaborative Editing

**Protocol**: WebSocket + Operational Transformation
**Architecture**: Central server with conflict resolution
**Features**:

- Real-time document editing
- Cursor tracking
- Presence awareness
- Undo/redo support
- Version history

**Files**:

- `collaborative-editing/` - Collaborative editor example

---

## Quick Start

Each use case includes:

1. **Backend Implementation** (Kotlin/Spring Boot)
   - Service layer
   - Message handlers
   - Data models
   - Configuration

2. **Frontend Implementation** (Flutter/Dart)
   - UI components
   - State management
   - Connection handling
   - Error recovery

3. **Docker Compose** for local development
   - Application services
   - Message brokers
   - Databases
   - Monitoring stack

4. **Tests**
   - Unit tests
   - Integration tests
   - E2E tests

---

## Running Examples

### Prerequisites

- Docker and Docker Compose
- Java 17+
- Flutter SDK (for mobile examples)
- Node.js (for web examples)

### Start Example

```bash
cd use-case-examples/chat-app
docker-compose up -d
./gradlew bootRun
```

---

## Architecture Patterns

### Chat Application Pattern

```
┌─────────────┐
│   Client 1  │
└──────┬──────┘
       │ WebSocket
       ▼
┌─────────────────────┐
│  Spring Boot App    │
│  (STOMP Handler)    │
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Redis Pub/Sub      │
│  (Message Broker)   │
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Spring Boot App    │
│  (STOMP Handler)    │
└──────┬──────────────┘
       │ WebSocket
       ▼
┌─────────────┐
│   Client 2  │
└─────────────┘
```

### Video Conferencing Pattern

```
┌─────────────┐
│  Client A   │
└──────┬──────┘
       │ Signaling
       ▼
┌─────────────────────┐
│  Signaling Server   │
│  (WebSocket)        │
└──────┬──────────────┘
       │ Signaling
       ▼
┌─────────────┐
│  Client B   │
└──────┬──────┘
       │
       │ WebRTC P2P
       │ (Media)
       ▼
┌─────────────┐
│  Client A   │
└─────────────┘
```

### IoT Dashboard Pattern

```
┌──────────────┐
│ IoT Devices  │
└──────┬───────┘
       │ MQTT
       ▼
┌──────────────────┐
│  MQTT Broker     │
│  (Mosquitto)     │
└──────┬───────────┘
       │
       ├─ MQTT Consumer
       │  (Spring Boot)
       │
       ▼
┌──────────────────┐
│  Web Dashboard   │
│  (WebSocket)     │
└──────────────────┘
```

---

## Key Concepts Demonstrated

### 1. Multi-Tenancy

All examples implement tenant isolation:

- Tenant-specific topics/channels
- Data isolation at database level
- Tenant context propagation
- Per-tenant metrics

### 2. Scalability

Examples show scaling patterns:

- Redis pub/sub for WebSocket scaling
- Kafka for high-volume messaging
- Connection pooling
- Load balancing with sticky sessions

### 3. Reliability

Implementations include:

- Automatic reconnection
- Message acknowledgment
- Error handling and recovery
- Health checks

### 4. Observability

All examples include:

- Metrics collection
- Distributed tracing
- Structured logging
- Health endpoints

### 5. Security

Security patterns demonstrated:

- JWT authentication
- Message validation
- Rate limiting
- TLS/SSL encryption

---

## Testing Examples

Each use case includes comprehensive tests:

```bash
# Run unit tests
./gradlew test

# Run integration tests
./gradlew integrationTest

# Run E2E tests
./gradlew e2eTest

# Run load tests
./gradlew loadTest
```

---

## Monitoring

Each example includes monitoring setup:

```bash
# Access Grafana
http://localhost:3000

# Access Prometheus
http://localhost:9090

# Access Jaeger (tracing)
http://localhost:16686
```

---

## Performance Benchmarks

Typical performance metrics for each use case:

### Chat Application

- Message latency: 50-100ms (P95)
- Throughput: 10,000+ messages/sec
- Concurrent connections: 10,000+

### Video Conferencing

- Audio latency: 20-50ms
- Video latency: 50-100ms
- Participants per call: 50+

### IoT Dashboard

- Data ingestion: 100,000+ messages/sec
- Dashboard update latency: 100-500ms
- Concurrent devices: 1,000,000+

### Collaborative Editing

- Edit latency: 50-200ms
- Concurrent editors: 100+
- Document size: 10MB+

---

## Troubleshooting

### Connection Issues

```bash
# Check WebSocket connection
curl -i -N -H "Connection: Upgrade" \
  -H "Upgrade: websocket" \
  http://localhost:8080/ws

# Check MQTT connection
mosquitto_sub -h localhost -t "test/topic"
```

### Performance Issues

```bash
# Monitor connections
watch -n 1 'curl -s http://localhost:8080/actuator/metrics/websocket.connections.active'

# Check latency
curl http://localhost:8080/actuator/metrics/websocket.message.latency
```

---

## Contributing

When adding new use cases:

1. Create new directory under `use-case-examples/`
2. Include backend and frontend implementations
3. Add Docker Compose for local development
4. Include comprehensive tests
5. Document architecture and patterns
6. Add performance benchmarks
7. Include troubleshooting guide

---

## Related Documentation

- [Protocol Comparison](../protocol-comparison.md)
- [WebSocket Patterns](../websocket-patterns.md)
- [WebRTC Patterns](../webrtc-patterns.md)
- [MQTT Patterns](../mqtt-patterns.md)
- [Scaling & High Availability](../scaling-high-availability.md)
- [Security Patterns](../security-patterns.md)
- [Quality Standards](../../../.ai/control-sack/quality-standards.md)

---

**Last Updated**: November 2025
