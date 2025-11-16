package com.example.tenantmanagement.application

import com.example.tenantmanagement.domain.*
import com.github.benmanes.caffeine.cache.Cache
import com.github.benmanes.caffeine.cache.Caffeine
import org.springframework.data.redis.core.RedisTemplate
import org.springframework.stereotype.Service
import java.util.*
import java.util.concurrent.TimeUnit
import kotlin.random.Random

/**
 * Service for managing feature flags with multi-level caching
 * 
 * Caching strategy:
 * - L1: Caffeine (in-process, fast)
 * - L2: Redis (distributed, shared across instances)
 * - L3: Database (source of truth)
 */
@Service
class FeatureFlagService(
    private val featureFlagRepository: FeatureFlagRepository,
    private val redisTemplate: RedisTemplate<String, String>
) {
    
    // L1 cache: in-process cache with 5-minute TTL
    private val localCache: Cache<String, Boolean> = Caffeine.newBuilder()
        .expireAfterWrite(5, TimeUnit.MINUTES)
        .maximumSize(1000)
        .build()
    
    /**
     * Check if a feature is enabled for a tenant
     * 
     * Considers:
     * - Tenant-specific flags
     * - Plan-based flags
     * - Global flags
     * - Rollout percentage
     */
    fun isEnabled(flagKey: String, tenantId: UUID): Boolean {
        return isEnabled(flagKey, tenantId, userId = null)
    }
    
    /**
     * Check if a feature is enabled for a specific user (for rollout percentage)
     */
    fun isEnabled(flagKey: String, tenantId: UUID, userId: UUID?): Boolean {
        val cacheKey = "$flagKey:$tenantId:${userId ?: "global"}"
        
        // Check L1 cache
        localCache.getIfPresent(cacheKey)?.let { return it }
        
        // Check L2 cache (Redis)
        val redisKey = "feature_flag:$cacheKey"
        redisTemplate.opsForValue().get(redisKey)?.let { cached ->
            val result = cached.toBoolean()
            localCache.put(cacheKey, result)
            return result
        }
        
        // Check database and compute result
        val result = computeFeatureFlagState(flagKey, tenantId, userId)
        
        // Cache in Redis (1 hour TTL)
        redisTemplate.opsForValue().set(redisKey, result.toString(), 1, TimeUnit.HOURS)
        
        // Cache in local cache
        localCache.put(cacheKey, result)
        
        return result
    }
    
    /**
     * Get all enabled flags for a tenant
     */
    fun getEnabledFlags(tenantId: UUID): Map<String, Boolean> {
        val flags = featureFlagRepository.findByTenantId(tenantId)
            .plus(featureFlagRepository.findByScope(FeatureFlagScope.GLOBAL))
        
        return flags.associate { flag ->
            flag.key to isEnabled(flag.key, tenantId)
        }
    }
    
    /**
     * Create or update a feature flag
     */
    fun createOrUpdateFlag(flag: FeatureFlag): FeatureFlag {
        val saved = featureFlagRepository.save(flag)
        invalidateCache(flag.key, flag.tenantId)
        return saved
    }
    
    /**
     * Delete a feature flag
     */
    fun deleteFlag(flagKey: String, tenantId: UUID? = null) {
        featureFlagRepository.deleteByKeyAndTenantId(flagKey, tenantId)
        invalidateCache(flagKey, tenantId)
    }
    
    /**
     * Compute the actual feature flag state considering all scopes
     */
    private fun computeFeatureFlagState(
        flagKey: String,
        tenantId: UUID,
        userId: UUID?
    ): Boolean {
        // 1. Check tenant-specific flag (highest priority)
        featureFlagRepository.findByKeyAndScopeAndTenantId(
            flagKey, FeatureFlagScope.TENANT, tenantId
        )?.let { flag ->
            return evaluateFlag(flag, userId)
        }
        
        // 2. Check plan-based flag
        val tenantPlan = getTenantPlan(tenantId)
        featureFlagRepository.findByKeyAndScopeAndPlan(
            flagKey, FeatureFlagScope.PLAN, tenantPlan
        )?.let { flag ->
            return evaluateFlag(flag, userId)
        }
        
        // 3. Check environment-based flag
        val environment = System.getenv("SPRING_PROFILES_ACTIVE") ?: "production"
        featureFlagRepository.findByKeyAndScopeAndEnvironment(
            flagKey, FeatureFlagScope.ENVIRONMENT, environment
        )?.let { flag ->
            return evaluateFlag(flag, userId)
        }
        
        // 4. Check global flag (lowest priority)
        featureFlagRepository.findByKeyAndScope(
            flagKey, FeatureFlagScope.GLOBAL
        )?.let { flag ->
            return evaluateFlag(flag, userId)
        }
        
        // Default: feature is disabled if not found
        return false
    }
    
    /**
     * Evaluate a flag considering rollout percentage
     */
    private fun evaluateFlag(flag: FeatureFlag, userId: UUID?): Boolean {
        if (!flag.enabled) return false
        
        // If rollout is 100%, always enabled
        if (flag.rolloutPercentage == 100) return true
        
        // If rollout is 0%, always disabled
        if (flag.rolloutPercentage == 0) return false
        
        // Use user ID for consistent rollout (same user always gets same result)
        val seed = (userId?.toString() ?: "global").hashCode()
        val random = Random(seed.toLong())
        
        return random.nextInt(100) < flag.rolloutPercentage
    }
    
    /**
     * Get tenant plan (would be fetched from tenant service in real implementation)
     */
    private fun getTenantPlan(tenantId: UUID): TenantPlan {
        // TODO: Fetch from tenant service
        return TenantPlan.PRO
    }
    
    /**
     * Invalidate cache for a flag
     */
    private fun invalidateCache(flagKey: String, tenantId: UUID?) {
        // Invalidate Redis cache
        val pattern = "feature_flag:$flagKey:*"
        val keys = redisTemplate.keys(pattern)
        if (keys.isNotEmpty()) {
            redisTemplate.delete(keys)
        }
        
        // Invalidate local cache (best effort - can't invalidate by pattern)
        localCache.invalidateAll()
    }
}

/**
 * Repository interface for feature flags
 */
interface FeatureFlagRepository {
    fun save(flag: FeatureFlag): FeatureFlag
    fun findByKeyAndScopeAndTenantId(key: String, scope: FeatureFlagScope, tenantId: UUID): FeatureFlag?
    fun findByKeyAndScopeAndPlan(key: String, scope: FeatureFlagScope, plan: TenantPlan): FeatureFlag?
    fun findByKeyAndScopeAndEnvironment(key: String, scope: FeatureFlagScope, environment: String): FeatureFlag?
    fun findByKeyAndScope(key: String, scope: FeatureFlagScope): FeatureFlag?
    fun findByTenantId(tenantId: UUID): List<FeatureFlag>
    fun findByScope(scope: FeatureFlagScope): List<FeatureFlag>
    fun deleteByKeyAndTenantId(key: String, tenantId: UUID?)
}
