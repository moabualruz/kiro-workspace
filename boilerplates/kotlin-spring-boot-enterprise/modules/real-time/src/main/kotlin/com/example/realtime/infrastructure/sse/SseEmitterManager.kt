package com.example.realtime.infrastructure.sse

import org.springframework.stereotype.Service
import org.springframework.web.servlet.mvc.method.annotation.SseEmitter
import java.io.IOException
import java.util.concurrent.ConcurrentHashMap

/**
 * Manages Server-Sent Events (SSE) emitters for real-time notifications.
 * Supports tenant-aware and user-specific event streaming.
 */
@Service
class SseEmitterManager {

    private val emitters = ConcurrentHashMap<String, SseEmitter>()
    private val tenantEmitters = ConcurrentHashMap<String, MutableSet<String>>()

    /**
     * Create and register a new SSE emitter for a user
     */
    fun createEmitter(userId: String, tenantId: String): SseEmitter {
        val emitter = SseEmitter(300000L) // 5 minute timeout

        val emitterId = "$tenantId:$userId"
        emitters[emitterId] = emitter

        tenantEmitters.computeIfAbsent(tenantId) { ConcurrentHashMap.newKeySet() }
            .add(emitterId)

        // Handle emitter timeout/completion
        emitter.onCompletion { removeEmitter(emitterId) }
        emitter.onTimeout { removeEmitter(emitterId) }
        emitter.onError { removeEmitter(emitterId) }

        return emitter
    }

    /**
     * Send event to specific user
     */
    fun sendToUser(userId: String, tenantId: String, event: SseEvent) {
        val emitterId = "$tenantId:$userId"
        emitters[emitterId]?.let {
            try {
                it.send(SseEmitter.event()
                    .id(event.id)
                    .name(event.name)
                    .data(event.data)
                    .reconnectTime(event.reconnectTime)
                    .build())
            } catch (e: IOException) {
                removeEmitter(emitterId)
            }
        }
    }

    /**
     * Broadcast event to all users in a tenant
     */
    fun broadcastToTenant(tenantId: String, event: SseEvent) {
        tenantEmitters[tenantId]?.forEach { emitterId ->
            emitters[emitterId]?.let {
                try {
                    it.send(SseEmitter.event()
                        .id(event.id)
                        .name(event.name)
                        .data(event.data)
                        .reconnectTime(event.reconnectTime)
                        .build())
                } catch (e: IOException) {
                    removeEmitter(emitterId)
                }
            }
        }
    }

    /**
     * Remove emitter and clean up
     */
    private fun removeEmitter(emitterId: String) {
        emitters.remove(emitterId)
        val tenantId = emitterId.split(":")[0]
        tenantEmitters[tenantId]?.remove(emitterId)
    }

    /**
     * Get active emitter count for tenant
     */
    fun getEmitterCount(tenantId: String): Int {
        return tenantEmitters[tenantId]?.size ?: 0
    }
}

data class SseEvent(
    val id: String,
    val name: String,
    val data: Any,
    val reconnectTime: Long = 5000L
)
