package com.example.realtime.infrastructure.observability

import io.micrometer.core.instrument.Counter
import io.micrometer.core.instrument.Gauge
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Timer
import org.springframework.stereotype.Service
import java.util.concurrent.atomic.AtomicInteger

/**
 * Observability metrics for real-time communication.
 * Tracks WebSocket connections, messages, and performance.
 */
@Service
class RealTimeMetrics(
    private val meterRegistry: MeterRegistry
) {

    private val activeWebSocketConnections = AtomicInteger(0)
    private val activeSseConnections = AtomicInteger(0)
    private val activeGrpcStreams = AtomicInteger(0)

    private val websocketMessagesCounter: Counter
    private val sseEventsCounter: Counter
    private val grpcMessagesCounter: Counter
    private val connectionErrorsCounter: Counter
    private val messageLatencyTimer: Timer

    init {
        // Register gauges for active connections
        Gauge.gauge("realtime.websocket.connections.active", activeWebSocketConnections)
            .register(meterRegistry)

        Gauge.gauge("realtime.sse.connections.active", activeSseConnections)
            .register(meterRegistry)

        Gauge.gauge("realtime.grpc.streams.active", activeGrpcStreams)
            .register(meterRegistry)

        // Register counters
        websocketMessagesCounter = Counter.builder("realtime.websocket.messages.total")
            .description("Total WebSocket messages processed")
            .register(meterRegistry)

        sseEventsCounter = Counter.builder("realtime.sse.events.total")
            .description("Total SSE events sent")
            .register(meterRegistry)

        grpcMessagesCounter = Counter.builder("realtime.grpc.messages.total")
            .description("Total gRPC messages processed")
            .register(meterRegistry)

        connectionErrorsCounter = Counter.builder("realtime.connection.errors.total")
            .description("Total connection errors")
            .register(meterRegistry)

        // Register timer
        messageLatencyTimer = Timer.builder("realtime.message.latency")
            .description("Message processing latency")
            .register(meterRegistry)
    }

    fun recordWebSocketConnectionOpened() {
        activeWebSocketConnections.incrementAndGet()
    }

    fun recordWebSocketConnectionClosed() {
        activeWebSocketConnections.decrementAndGet()
    }

    fun recordWebSocketMessage() {
        websocketMessagesCounter.increment()
    }

    fun recordSseConnectionOpened() {
        activeSseConnections.incrementAndGet()
    }

    fun recordSseConnectionClosed() {
        activeSseConnections.decrementAndGet()
    }

    fun recordSseEvent() {
        sseEventsCounter.increment()
    }

    fun recordGrpcStreamOpened() {
        activeGrpcStreams.incrementAndGet()
    }

    fun recordGrpcStreamClosed() {
        activeGrpcStreams.decrementAndGet()
    }

    fun recordGrpcMessage() {
        grpcMessagesCounter.increment()
    }

    fun recordConnectionError() {
        connectionErrorsCounter.increment()
    }

    fun recordMessageLatency(durationMs: Long) {
        messageLatencyTimer.record(durationMs, java.util.concurrent.TimeUnit.MILLISECONDS)
    }

    fun getActiveWebSocketConnections(): Int = activeWebSocketConnections.get()
    fun getActiveSseConnections(): Int = activeSseConnections.get()
    fun getActiveGrpcStreams(): Int = activeGrpcStreams.get()
}
