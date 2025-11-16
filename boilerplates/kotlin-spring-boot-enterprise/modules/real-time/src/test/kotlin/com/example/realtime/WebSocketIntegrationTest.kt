package com.example.realtime

import com.example.realtime.infrastructure.websocket.MultiTenantMessageRouter
import com.example.realtime.interfaces.ChatMessageDto
import org.junit.jupiter.api.BeforeEach
import org.junit.jupiter.api.Test
import org.springframework.beans.factory.annotation.Autowired
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.messaging.simp.SimpMessagingTemplate
import org.springframework.test.context.TestPropertySource
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@SpringBootTest
@AutoConfigureMockMvc
@TestPropertySource(properties = [
    "spring.websocket.enabled=true"
])
class WebSocketIntegrationTest {

    @Autowired
    private lateinit var messageRouter: MultiTenantMessageRouter

    @Autowired
    private lateinit var messagingTemplate: SimpMessagingTemplate

    private val testTenantId = "tenant-1"
    private val testUserId = "user-1"
    private val testSessionId = "session-1"

    @BeforeEach
    fun setUp() {
        // Clear any existing connections
    }

    @Test
    fun testTrackConnection() {
        messageRouter.trackConnection(testTenantId, testUserId, testSessionId)
        
        val connections = messageRouter.getActiveConnections(testTenantId)
        assertTrue(connections.contains("$testUserId:$testSessionId"))
    }

    @Test
    fun testRemoveConnection() {
        messageRouter.trackConnection(testTenantId, testUserId, testSessionId)
        messageRouter.removeConnection(testTenantId, testUserId, testSessionId)
        
        val connections = messageRouter.getActiveConnections(testTenantId)
        assertTrue(connections.isEmpty())
    }

    @Test
    fun testGetConnectionCount() {
        messageRouter.trackConnection(testTenantId, testUserId, testSessionId)
        messageRouter.trackConnection(testTenantId, "user-2", "session-2")
        
        val count = messageRouter.getConnectionCount(testTenantId)
        assertEquals(2, count)
    }

    @Test
    fun testTenantIsolation() {
        val tenant2 = "tenant-2"
        
        messageRouter.trackConnection(testTenantId, testUserId, testSessionId)
        messageRouter.trackConnection(tenant2, "user-2", "session-2")
        
        val tenant1Connections = messageRouter.getActiveConnections(testTenantId)
        val tenant2Connections = messageRouter.getActiveConnections(tenant2)
        
        assertEquals(1, tenant1Connections.size)
        assertEquals(1, tenant2Connections.size)
    }
}
