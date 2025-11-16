package com.example.realtime.infrastructure.ratelimit

import io.github.bucket4j.Bandwidth
import io.github.bucket4j.Bucket
import io.github.bucket4j.Bucket4j
import io.github.bucket4j.Refill
import org.springframework.stereotype.Service
import java.time.Duration
import java.util.concurrent.ConcurrentHashMap

/**
 * Rate limiter for WebSocket and real-time connections.
 * Prevents abuse and ensures fair resource allocation.
 */
@Service
class RateLimiter {

    private val buckets = ConcurrentHashMap<String, Bucket>()

    /**
     * Check if connection is allowed for user
     */
    fun allowConnection(userId: String, tenantId: String): Boolean {
        val key = "$tenantId:$userId:connection"
        val bucket = getBucket(key, 10, Duration.ofMinutes(1))
        return bucket.tryConsume(1)
    }

    /**
     * Check if message is allowed for user
     */
    fun allowMessage(userId: String, tenantId: String): Boolean {
        val key = "$tenantId:$userId:message"
        val bucket = getBucket(key, 100, Duration.ofMinutes(1))
        return bucket.tryConsume(1)
    }

    /**
     * Check if broadcast is allowed for user
     */
    fun allowBroadcast(userId: String, tenantId: String): Boolean {
        val key = "$tenantId:$userId:broadcast"
        val bucket = getBucket(key, 5, Duration.ofMinutes(1))
        return bucket.tryConsume(1)
    }

    /**
     * Get or create bucket with specified limits
     */
    private fun getBucket(key: String, capacity: Long, duration: Duration): Bucket {
        return buckets.computeIfAbsent(key) {
            val bandwidth = Bandwidth.classic(capacity, Refill.intervally(capacity, duration))
            Bucket4j.builder()
                .addLimit(bandwidth)
                .build()
        }
    }

    /**
     * Get remaining tokens for user
     */
    fun getRemainingTokens(userId: String, tenantId: String, type: String): Long {
        val key = "$tenantId:$userId:$type"
        return buckets[key]?.estimateAbilityToConsume(1)?.roundedTokensToConsume ?: 0L
    }
}
