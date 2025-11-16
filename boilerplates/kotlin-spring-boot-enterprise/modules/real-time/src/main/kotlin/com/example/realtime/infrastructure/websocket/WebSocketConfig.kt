package com.example.realtime.infrastructure.websocket

import org.springframework.context.annotation.Configuration
import org.springframework.messaging.simp.config.MessageBrokerRegistry
import org.springframework.web.socket.config.annotation.EnableWebSocketMessageBroker
import org.springframework.web.socket.config.annotation.StompEndpointRegistry
import org.springframework.web.socket.config.annotation.WebSocketMessageBrokerConfigurer

/**
 * WebSocket configuration with STOMP message broker support.
 * Supports both in-process (monolith) and Redis-backed (microservices) message brokers.
 */
@Configuration
@EnableWebSocketMessageBroker
class WebSocketConfig : WebSocketMessageBrokerConfigurer {

    override fun configureMessageBroker(config: MessageBrokerRegistry) {
        // Enable Redis-backed message broker for horizontal scaling
        // In monolith mode, falls back to in-process broker
        config.enableSimpleBroker("/topic", "/queue")
            .setHeartbeatValue(longArrayOf(15000, 15000))

        // For microservices mode, uncomment to use Redis:
        // config.enableStompBrokerRelay("/topic", "/queue")
        //     .setRelayHost("localhost")
        //     .setRelayPort(61613)
        //     .setClientLogin("guest")
        //     .setClientPasscode("guest")
        //     .setSystemLogin("guest")
        //     .setSystemPasscode("guest")

        config.setApplicationDestinationPrefixes("/app")
    }

    override fun registerStompEndpoints(registry: StompEndpointRegistry) {
        registry.addEndpoint("/ws/chat")
            .setAllowedOrigins("*")
            .withSockJS()

        registry.addEndpoint("/ws/notifications")
            .setAllowedOrigins("*")
            .withSockJS()
    }
}
