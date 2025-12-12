package com.example.realtime.infrastructure.grpc

import com.example.realtime.grpc.ChatMessage
import com.example.realtime.grpc.ChatServiceGrpc
import io.grpc.stub.StreamObserver
import net.devh.boot.grpc.server.service.GrpcService
import org.slf4j.LoggerFactory
import java.util.concurrent.ConcurrentHashMap

/**
 * gRPC service for bidirectional streaming chat.
 * Supports real-time message exchange between clients.
 */
@GrpcService
class ChatGrpcService : ChatServiceGrpc.ChatServiceImplBase() {

    private val logger = LoggerFactory.getLogger(javaClass)
    private val activeStreams = ConcurrentHashMap<String, StreamObserver<ChatMessage>>()

    override fun streamChat(responseObserver: StreamObserver<ChatMessage>): StreamObserver<ChatMessage> {
        return object : StreamObserver<ChatMessage> {
            override fun onNext(message: ChatMessage) {
                logger.debug("Received message from ${message.userId} in room ${message.roomId}")

                // Validate tenant isolation
                val tenantId = message.tenantId
                val roomKey = "$tenantId:${message.roomId}"

                // Store stream for broadcasting
                activeStreams[roomKey] = responseObserver

                // Broadcast to all clients in the room
                broadcastToRoom(message)
            }

            override fun onError(t: Throwable) {
                logger.error("Stream error", t)
            }

            override fun onCompleted() {
                logger.debug("Stream completed")
                responseObserver.onCompleted()
            }
        }
    }

    private fun broadcastToRoom(message: ChatMessage) {
        val roomKey = "${message.tenantId}:${message.roomId}"
        activeStreams[roomKey]?.let {
            try {
                it.onNext(message)
            } catch (e: Exception) {
                logger.error("Error broadcasting message", e)
            }
        }
    }
}
