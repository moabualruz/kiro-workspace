package com.example.realtime.interfaces

import com.example.realtime.infrastructure.websocket.MultiTenantMessageRouter
import org.springframework.messaging.handler.annotation.DestinationVariable
import org.springframework.messaging.handler.annotation.MessageMapping
import org.springframework.messaging.handler.annotation.Payload
import org.springframework.messaging.handler.annotation.SendTo
import org.springframework.messaging.simp.annotation.SubscribeMapping
import org.springframework.stereotype.Controller
import org.springframework.web.bind.annotation.GetMapping
import org.springframework.web.bind.annotation.PathVariable
import org.springframework.web.bind.annotation.PostMapping
import org.springframework.web.bind.annotation.RequestBody
import org.springframework.web.bind.annotation.RequestMapping
import org.springframework.web.bind.annotation.RestController
import java.time.Instant
import java.util.*

/**
 * WebSocket controller for real-time chat messaging.
 * Handles STOMP message routing with tenant isolation.
 */
@Controller
class ChatController(
    private val messageRouter: MultiTenantMessageRouter
) {

    /**
     * Handle incoming chat messages and broadcast to room
     */
    @MessageMapping("/chat/{tenantId}/{roomId}")
    @SendTo("/topic/tenant/{tenantId}/room/{roomId}")
    fun handleChatMessage(
        @DestinationVariable tenantId: String,
        @DestinationVariable roomId: String,
        @Payload message: ChatMessageDto
    ): ChatMessageDto {
        return message.copy(
            id = UUID.randomUUID().toString(),
            timestamp = Instant.now().toEpochMilli()
        )
    }

    /**
     * Subscribe to room notifications
     */
    @SubscribeMapping("/topic/tenant/{tenantId}/room/{roomId}")
    fun subscribeToRoom(
        @DestinationVariable tenantId: String,
        @DestinationVariable roomId: String
    ): String {
        return "Connected to room $roomId in tenant $tenantId"
    }

    /**
     * Send direct message to user
     */
    @MessageMapping("/direct/{tenantId}/{userId}")
    fun sendDirectMessage(
        @DestinationVariable tenantId: String,
        @DestinationVariable userId: String,
        @Payload message: DirectMessageDto
    ) {
        messageRouter.sendToUser(
            tenantId,
            userId,
            "/queue/messages",
            message.copy(
                id = UUID.randomUUID().toString(),
                timestamp = Instant.now().toEpochMilli()
            )
        )
    }
}

/**
 * REST controller for chat management
 */
@RestController
@RequestMapping("/api/chat")
class ChatManagementController(
    private val messageRouter: MultiTenantMessageRouter
) {

    /**
     * Get active connections for tenant
     */
    @GetMapping("/{tenantId}/connections")
    fun getConnections(@PathVariable tenantId: String): ConnectionStatsDto {
        return ConnectionStatsDto(
            tenantId = tenantId,
            activeConnections = messageRouter.getConnectionCount(tenantId),
            connections = messageRouter.getActiveConnections(tenantId).toList()
        )
    }

    /**
     * Broadcast announcement to all users in tenant
     */
    @PostMapping("/{tenantId}/broadcast")
    fun broadcastAnnouncement(
        @PathVariable tenantId: String,
        @RequestBody announcement: AnnouncementDto
    ): Map<String, Any> {
        messageRouter.broadcastToTenant(
            tenantId,
            "/announcements",
            announcement
        )
        return mapOf("status" to "sent", "tenantId" to tenantId)
    }
}

data class ChatMessageDto(
    val id: String = "",
    val tenantId: String,
    val userId: String,
    val roomId: String,
    val content: String,
    val timestamp: Long = 0L
)

data class DirectMessageDto(
    val id: String = "",
    val tenantId: String,
    val fromUserId: String,
    val toUserId: String,
    val content: String,
    val timestamp: Long = 0L
)

data class AnnouncementDto(
    val title: String,
    val message: String,
    val priority: String = "normal"
)

data class ConnectionStatsDto(
    val tenantId: String,
    val activeConnections: Int,
    val connections: List<String>
)
