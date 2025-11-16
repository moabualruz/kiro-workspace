package com.example.tenantmanagement.application

import com.example.tenantmanagement.domain.*
import com.github.vladimir.bukhtoyarov.bucket4j.Bandwidth
import com.github.vladimir.bukhtoyarov.bucket4j.Bucket
import com.github.vladimir.bukhtoyarov.bucket4j.Bucket4j
import com.github.vladimir.bukhtoyarov.bucket4j.Refill
import org.springframework.data.redis.core.RedisTemplate
import org.springframework.stereotype.Service
import java.time.Duration
import java.util.*
import java.util.concurrent.ConcurrentHashMap

/**
 * Service for enforcing tenant quotas using token bucket algorithm
 * 
 * Supports:
 * - Rate limiting (requests per time period)
 * - Storage limits
 * - User limits
 * - Feature limits
 */
@Service
class QuotaEnforcementService(
    private val tenantQuotaRepository: TenantQuotaRepository,
    private val usageMeteringService: UsageMeteringService,
    private val redisTemplate: RedisTemplate<String, String>
) {
    
    // Local bucket cache for rate limiting
    private val buckets = ConcurrentHashMap<String, Bucket>()
    
    /**
     * Check if a tenant has quota available for an operation
     */
    fun checkQuota(tenantId: UUID, quotaType: QuotaType): Boolean {
        val quota = getQuota(tenantId, quotaType)
        val current = getCurrentUsage(tenantId, quotaType)
        return current < quota.limit
    }
    
    /**
     * Get current quota usage for a tenant
     */
    fun getQuotaUsage(tenantId: UUID, quotaType: QuotaType): QuotaUsage {
        val quota = getQuota(tenantId, quotaType)
        val current = getCurrentUsage(tenantId, quotaType)
        
        return QuotaUsage(
            tenantId = tenantId,
            quotaType = quotaType,
            current = current,
            limit = quota.limit
        )
    }
    
    /**
     * Enforce quota - throws exception if exceeded
     */
    fun enforceQuota(tenantId: UUID, quotaType: QuotaType) {
        if (!checkQuota(tenantId, quotaType)) {
            val usage = getQuotaUsage(tenantId, quotaType)
            throw QuotaExceededException(
                tenantId = tenantId,
                quotaType = quotaType,
                current = usage.current,
                limit = usage.limit
            )
        }
    }
    
    /**
     * Rate limit using token bucket algorithm
     * Returns true if request is allowed, false if rate limited
     */
    fun allowRequest(tenantId: UUID): Boolean {
        val bucket = getBucket(tenantId)
        return bucket.tryConsume(1)
    }
    
    /**
     * Get all quotas for a tenant
     */
    fun getTenantQuotas(tenantId: UUID): Map<QuotaType, QuotaUsage> {
        val quota = tenantQuotaRepository.findByTenantId(tenantId)
            ?: return emptyMap()
        
        return quota.limits.keys.associate { quotaType ->
            quotaType to getQuotaUsage(tenantId, quotaType)
        }
    }
    
    /**
     * Update quota for a tenant
     */
    fun updateQuota(tenantId: UUID, quotaType: QuotaType, newLimit: Long) {
        val quota = tenantQuotaRepository.findByTenantId(tenantId)
            ?: throw IllegalArgumentException("Quota not found for tenant $tenantId")
        
        val updatedLimits = quota.limits.toMutableMap()
        updatedLimits[quotaType] = newLimit
        
        val updated = quota.copy(limits = updatedLimits)
        tenantQuotaRepository.save(updated)
        
        // Invalidate bucket cache
        buckets.remove("$tenantId:api_calls")
    }
    
    /**
     * Get quota limit for a tenant and type
     */
    private fun getQuota(tenantId: UUID, quotaType: QuotaType): TenantQuota {
        return tenantQuotaRepository.findByTenantId(tenantId)
            ?: throw IllegalArgumentException("Quota not found for tenant $tenantId")
    }
    
    /**
     * Get current usage for a quota type
     */
    private fun getCurrentUsage(tenantId: UUID, quotaType: QuotaType): Long {
        return when (quotaType) {
            QuotaType.API_CALLS_PER_HOUR -> {
                val usage = usageMeteringService.getCurrentHourlyUsage(tenantId)
                usage[UsageMetricType.API_CALL] ?: 0L
            }
            QuotaType.STORAGE_GB -> {
                val usage = usageMeteringService.getCurrentHourlyUsage(tenantId)
                val bytes = usage[UsageMetricType.STORAGE_BYTES] ?: 0L
                bytes / (1024 * 1024 * 1024)  // Convert to GB
            }
            QuotaType.MAX_USERS -> {
                // TODO: Fetch from user service
                0L
            }
            QuotaType.MAX_WORKFLOWS -> {
                // TODO: Fetch from workflow service
                0L
            }
            QuotaType.KAFKA_MESSAGES_PER_DAY -> {
                val usage = usageMeteringService.getRecentUsage(tenantId, 1440)  // 24 hours
                usage[UsageMetricType.KAFKA_MESSAGES] ?: 0L
            }
        }
    }
    
    /**
     * Get or create token bucket for rate limiting
     */
    private fun getBucket(tenantId: UUID): Bucket {
        val key = "$tenantId:api_calls"
        
        return buckets.getOrPut(key) {
            // 1000 requests per minute
            val bandwidth = Bandwidth.classic(1000, Refill.intervally(1000, Duration.ofMinutes(1)))
            Bucket4j.builder()
                .addLimit(bandwidth)
                .build()
        }
    }
}

/**
 * Repository interface for tenant quotas
 */
interface TenantQuotaRepository {
    fun save(quota: TenantQuota): TenantQuota
    fun findByTenantId(tenantId: UUID): TenantQuota?
}
