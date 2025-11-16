package com.example.realtime

import com.example.realtime.infrastructure.ratelimit.RateLimiter
import org.junit.jupiter.api.Test
import org.springframework.beans.factory.annotation.Autowired
import org.springframework.boot.test.context.SpringBootTest
import kotlin.test.assertFalse
import kotlin.test.assertTrue

@SpringBootTest
class RateLimiterTest {

    @Autowired
    private lateinit var rateLimiter: RateLimiter

    private val testTenantId = "tenant-1"
    private val testUserId = "user-1"

    @Test
    fun testAllowConnection() {
        val allowed = rateLimiter.allowConnection(testUserId, testTenantId)
        assertTrue(allowed)
    }

    @Test
    fun testAllowMessage() {
        val allowed = rateLimiter.allowMessage(testUserId, testTenantId)
        assertTrue(allowed)
    }

    @Test
    fun testAllowBroadcast() {
        val allowed = rateLimiter.allowBroadcast(testUserId, testTenantId)
        assertTrue(allowed)
    }

    @Test
    fun testConnectionRateLimit() {
        // Allow 10 connections per minute
        repeat(10) {
            assertTrue(rateLimiter.allowConnection(testUserId, testTenantId))
        }
        
        // 11th should be rejected
        assertFalse(rateLimiter.allowConnection(testUserId, testTenantId))
    }

    @Test
    fun testMessageRateLimit() {
        // Allow 100 messages per minute
        repeat(100) {
            assertTrue(rateLimiter.allowMessage(testUserId, testTenantId))
        }
        
        // 101st should be rejected
        assertFalse(rateLimiter.allowMessage(testUserId, testTenantId))
    }

    @Test
    fun testBroadcastRateLimit() {
        // Allow 5 broadcasts per minute
        repeat(5) {
            assertTrue(rateLimiter.allowBroadcast(testUserId, testTenantId))
        }
        
        // 6th should be rejected
        assertFalse(rateLimiter.allowBroadcast(testUserId, testTenantId))
    }

    @Test
    fun testTenantIsolation() {
        val tenant2 = "tenant-2"
        
        // Use up quota for tenant 1
        repeat(10) {
            rateLimiter.allowConnection(testUserId, testTenantId)
        }
        
        // Tenant 2 should still have quota
        assertTrue(rateLimiter.allowConnection(testUserId, tenant2))
    }
}
