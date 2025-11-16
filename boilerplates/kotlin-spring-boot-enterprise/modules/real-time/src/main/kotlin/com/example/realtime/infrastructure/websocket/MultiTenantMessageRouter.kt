package com.example.realtime.infrastructure.websocket

import org.springframework.messaging.simp.SimpMessagingTemplate
import org.springframework.stereotype.Service
import java.util.concurrent.ConcurrentHashMap

/**
 * Routes WebSocket messages to tenant-specific channels.
 * Ensures tenant isolation and supports both user-specific and broadcast messaging.
 */
@Service
class MultiTenantMessageRouter(
    private val messagingTemplate: SimpMessagingTemplate
) {

    // Track active connections per tenant
    private val tenantConnections = ConcurrentHashMap<String, MutableSet<String>>()

    /**
     * Send message to specific user in a tenant
     */
    fun sendToUser(tenantId: String, userId: String, destination: String, payload: Any) {
        val userDestination = "/user/$userId$destination"
        messagingTemplate.convertAndSend(userDestination, payload)
    }

    /**
     * Broadcast message to all users in a tenant
     */
    fun broadcastToTenant(tenantId: String, destination: String, payload: Any) {
        val tenantDestination = "/topic/tenant/$tenantId$destination"
        messagingTemplate.convertAndSend(tenantDestination, payload)
    }

    /**
     * Send message to specific group within a tenant
     */
    fun sendToGroup(tenantId: String, groupId: String, destination: String, payload: Any) {
        val groupDestination = "/topic/tenant/$tenantId/group/$groupId$destination"
        messagingTemplate.convertAndSend(groupDestination, payload)
    }

    /**
     * Track user connection
     */
    fun trackConnection(tenantId: String, userId: String, sessionId: String) {
        tenantConnections.computeIfAbsent(tenantId) { ConcurrentHashMap.newKeySet() }
            .add("$userId:$sessionId")
    }

    /**
     * Remove user connection
     */
    fun removeConnection(tenantId: String, userId: String, sessionId: String) {
        tenantConnections[tenantId]?.remove("$userId:$sessionId")
    }

    /**
     * Get active connections for tenant
     */
    fun getActiveConnections(tenantId: String): Set<String> {
        return tenantConnections[tenantId] ?: emptySet()
    }

    /**
     * Get connection count for tenant
     */
    fun getConnectionCount(tenantId: String): Int {
        return tenantConnections[tenantId]?.size ?: 0
    }
}
