package com.example.realtime

import com.example.realtime.infrastructure.sse.SseEmitterManager
import com.example.realtime.infrastructure.sse.SseEvent
import org.junit.jupiter.api.Test
import org.springframework.beans.factory.annotation.Autowired
import org.springframework.boot.test.context.SpringBootTest
import kotlin.test.assertEquals
import kotlin.test.assertNotNull

@SpringBootTest
class SseIntegrationTest {

    @Autowired
    private lateinit var sseEmitterManager: SseEmitterManager

    private val testTenantId = "tenant-1"
    private val testUserId = "user-1"

    @Test
    fun testCreateEmitter() {
        val emitter = sseEmitterManager.createEmitter(testUserId, testTenantId)
        assertNotNull(emitter)
    }

    @Test
    fun testGetEmitterCount() {
        sseEmitterManager.createEmitter(testUserId, testTenantId)
        sseEmitterManager.createEmitter("user-2", testTenantId)
        
        val count = sseEmitterManager.getEmitterCount(testTenantId)
        assertEquals(2, count)
    }

    @Test
    fun testMultipleTenantIsolation() {
        val tenant2 = "tenant-2"
        
        sseEmitterManager.createEmitter(testUserId, testTenantId)
        sseEmitterManager.createEmitter("user-2", tenant2)
        
        val tenant1Count = sseEmitterManager.getEmitterCount(testTenantId)
        val tenant2Count = sseEmitterManager.getEmitterCount(tenant2)
        
        assertEquals(1, tenant1Count)
        assertEquals(1, tenant2Count)
    }

    @Test
    fun testSendEvent() {
        sseEmitterManager.createEmitter(testUserId, testTenantId)
        
        val event = SseEvent(
            id = "event-1",
            name = "test-event",
            data = mapOf("message" to "test"),
            reconnectTime = 5000L
        )
        
        // Should not throw exception
        sseEmitterManager.sendToUser(testUserId, testTenantId, event)
    }
}
