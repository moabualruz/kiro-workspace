package com.example.realtime.interfaces

import com.example.realtime.infrastructure.sse.SseEmitterManager
import com.example.realtime.infrastructure.sse.SseEvent
import org.springframework.http.MediaType
import org.springframework.web.bind.annotation.GetMapping
import org.springframework.web.bind.annotation.PathVariable
import org.springframework.web.bind.annotation.PostMapping
import org.springframework.web.bind.annotation.RequestBody
import org.springframework.web.bind.annotation.RequestMapping
import org.springframework.web.bind.annotation.RestController
import org.springframework.web.servlet.mvc.method.annotation.SseEmitter
import java.util.*

/**
 * REST controller for Server-Sent Events (SSE) notifications.
 * Provides real-time notification streaming to clients.
 */
@RestController
@RequestMapping("/api/notifications")
class NotificationController(
    private val sseEmitterManager: SseEmitterManager
) {

    /**
     * Subscribe to SSE notifications for a user
     */
    @GetMapping(
        "/{tenantId}/{userId}/subscribe",
        produces = [MediaType.TEXT_EVENT_STREAM_VALUE]
    )
    fun subscribe(
        @PathVariable tenantId: String,
        @PathVariable userId: String
    ): SseEmitter {
        return sseEmitterManager.createEmitter(userId, tenantId)
    }

    /**
     * Send notification to specific user
     */
    @PostMapping("/{tenantId}/{userId}/send")
    fun sendNotification(
        @PathVariable tenantId: String,
        @PathVariable userId: String,
        @RequestBody notification: NotificationDto
    ): Map<String, Any> {
        val event = SseEvent(
            id = UUID.randomUUID().toString(),
            name = notification.type,
            data = notification,
            reconnectTime = 5000L
        )
        sseEmitterManager.sendToUser(userId, tenantId, event)
        return mapOf("status" to "sent", "notificationId" to event.id)
    }

    /**
     * Broadcast notification to all users in tenant
     */
    @PostMapping("/{tenantId}/broadcast")
    fun broadcastNotification(
        @PathVariable tenantId: String,
        @RequestBody notification: NotificationDto
    ): Map<String, Any> {
        val event = SseEvent(
            id = UUID.randomUUID().toString(),
            name = notification.type,
            data = notification,
            reconnectTime = 5000L
        )
        sseEmitterManager.broadcastToTenant(tenantId, event)
        return mapOf("status" to "sent", "notificationId" to event.id)
    }

    /**
     * Get active notification subscribers for tenant
     */
    @GetMapping("/{tenantId}/subscribers")
    fun getSubscribers(@PathVariable tenantId: String): Map<String, Any> {
        return mapOf(
            "tenantId" to tenantId,
            "activeSubscribers" to sseEmitterManager.getEmitterCount(tenantId)
        )
    }
}

data class NotificationDto(
    val type: String,
    val title: String,
    val message: String,
    val data: Map<String, Any> = emptyMap()
)
