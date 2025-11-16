package com.example.realtime

import com.example.realtime.infrastructure.ratelimit.RateLimiter
import com.example.realtime.infrastructure.sse.SseEmitterManager
import com.example.realtime.infrastructure.websocket.MultiTenantMessageRouter
import org.junit.jupiter.api.BeforeEach
import org.junit.jupiter.api.Test
import org.springframework.beans.factory.annotation.Autowired
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.test.context.TestPropertySource
import org.springframework.test.web.servlet.MockMvc
import org.springframework.test.web.servlet.get
import org.springframework.test.web.servlet.post
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * Integration tests for real-time communication module.
 * Tests WebSocket, SSE, and gRPC functionality with multi-tenant isolation.
 */
@SpringBootTest
@AutoConfigureMockMvc
@TestPropertySource(properties = [
    "spring.websocket.enabled=true",
    "grpc.server.port=9090"
])
class RealTimeIntegrationTest {

    @Autowired
    private lateinit var mockMvc: MockMvc

    @Autowired
    private lateinit var messageRouter: MultiTenantMessageRouter

    @Autowired
    private lateinit var sseEmitterManager: SseEmitterManager

    @Autowired
    private lateinit var rateLimiter: RateLimiter

    private val testTenantId = "tenant-1"
    private val testUserId = "user-1"

    @BeforeEach
    fun setUp() {
        // Clear state before each test
    }

    @Test
    fun testWebSocketConnectionTracking() {
        messageRouter.trackConnection(testTenantId, testUserId, "session-1")
        
        val connections = messageRouter.getActiveConnections(testTenantId)
        assertTrue(connections.contains("$testUserId:session-1"))
        assertEquals(1, messageRouter.getConnectionCount(testTenantId))
    }

    @Test
    fun testMultiTenantWebSocketIsolation() {
        val tenant2 = "tenant-2"
        
        messageRouter.trackConnection(testTenantId, testUserId, "session-1")
        messageRouter.trackConnection(tenant2, "user-2", "session-2")
        
        val tenant1Connections = messageRouter.getActiveConnections(testTenantId)
        val tenant2Connections = messageRouter.getActiveConnections(tenant2)
        
        assertEquals(1, tenant1Connections.size)
        assertEquals(1, tenant2Connections.size)
        assertTrue(tenant1Connections.contains("$testUserId:session-1"))
        assertTrue(tenant2Connections.contains("user-2:session-2"))
    }

    @Test
    fun testSseEmitterCreation() {
        val emitter = sseEmitterManager.createEmitter(testUserId, testTenantId)
        
        val count = sseEmitterManager.getEmitterCount(testTenantId)
        assertEquals(1, count)
    }

    @Test
    fun testMultipleSseEmitters() {
        sseEmitterManager.createEmitter(testUserId, testTenantId)
        sseEmitterManager.createEmitter("user-2", testTenantId)
        sseEmitterManager.createEmitter("user-3", testTenantId)
        
        val count = sseEmitterManager.getEmitterCount(testTenantId)
        assertEquals(3, count)
    }

    @Test
    fun testSseMultiTenantIsolation() {
        val tenant2 = "tenant-2"
        
        sseEmitterManager.createEmitter(testUserId, testTenantId)
        sseEmitterManager.createEmitter("user-2", tenant2)
        
        val tenant1Count = sseEmitterManager.getEmitterCount(testTenantId)
        val tenant2Count = sseEmitterManager.getEmitterCount(tenant2)
        
        assertEquals(1, tenant1Count)
        assertEquals(1, tenant2Count)
    }

    @Test
    fun testRateLimitingConnection() {
        // Allow 10 connections per minute
        repeat(10) {
            assertTrue(rateLimiter.allowConnection(testUserId, testTenantId))
        }
        
        // 11th should be rejected
        assertTrue(!rateLimiter.allowConnection(testUserId, testTenantId))
    }

    @Test
    fun testRateLimitingMessage() {
        // Allow 100 messages per minute
        repeat(100) {
            assertTrue(rateLimiter.allowMessage(testUserId, testTenantId))
        }
        
        // 101st should be rejected
        assertTrue(!rateLimiter.allowMessage(testUserId, testTenantId))
    }

    @Test
    fun testRateLimitingBroadcast() {
        // Allow 5 broadcasts per minute
        repeat(5) {
            assertTrue(rateLimiter.allowBroadcast(testUserId, testTenantId))
        }
        
        // 6th should be rejected
        assertTrue(!rateLimiter.allowBroadcast(testUserId, testTenantId))
    }

    @Test
    fun testRateLimitMultiTenantIsolation() {
        val tenant2 = "tenant-2"
        
        // Use up quota for tenant 1
        repeat(10) {
            rateLimiter.allowConnection(testUserId, testTenantId)
        }
        
        // Tenant 2 should still have quota
        assertTrue(rateLimiter.allowConnection(testUserId, tenant2))
    }

    @Test
    fun testGetConnectionsEndpoint() {
        messageRouter.trackConnection(testTenantId, testUserId, "session-1")
        messageRouter.trackConnection(testTenantId, "user-2", "session-2")
        
        mockMvc.get("/api/chat/$testTenantId/connections")
            .andExpect {
                status { isOk() }
            }
    }

    @Test
    fun testBroadcastAnnouncementEndpoint() {
        mockMvc.post("/api/chat/$testTenantId/broadcast") {
            contentType = org.springframework.http.MediaType.APPLICATION_JSON
            content = """{"title":"Test","message":"Test announcement","priority":"high"}"""
        }.andExpect {
            status { isOk() }
        }
    }

    @Test
    fun testGetSubscribersEndpoint() {
        sseEmitterManager.createEmitter(testUserId, testTenantId)
        
        mockMvc.get("/api/notifications/$testTenantId/subscribers")
            .andExpect {
                status { isOk() }
            }
    }

    @Test
    fun testConnectionCleanup() {
        messageRouter.trackConnection(testTenantId, testUserId, "session-1")
        assertEquals(1, messageRouter.getConnectionCount(testTenantId))
        
        messageRouter.removeConnection(testTenantId, testUserId, "session-1")
        assertEquals(0, messageRouter.getConnectionCount(testTenantId))
    }

    @Test
    fun testConcurrentConnections() {
        val threads = mutableListOf<Thread>()
        
        repeat(10) { i ->
            val thread = Thread {
                messageRouter.trackConnection(testTenantId, "user-$i", "session-$i")
            }
            threads.add(thread)
            thread.start()
        }
        
        threads.forEach { it.join() }
        
        assertEquals(10, messageRouter.getConnectionCount(testTenantId))
    }
}
