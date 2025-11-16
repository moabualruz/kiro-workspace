package com.example.tenantmanagement.domain

import java.util.*

/**
 * Scope of a feature flag - determines which entities it applies to
 */
enum class FeatureFlagScope {
    GLOBAL,           // All tenants
    TENANT,           // Specific tenant
    PLAN,             // All tenants on a plan (free, pro, enterprise)
    ENVIRONMENT       // Dev, staging, production
}

/**
 * Tenant plan types for plan-scoped feature flags
 */
enum class TenantPlan {
    FREE,
    PRO,
    ENTERPRISE
}

/**
 * Domain model for a feature flag
 */
data class FeatureFlag(
    val id: UUID = UUID.randomUUID(),
    val key: String,
    val enabled: Boolean,
    val scope: FeatureFlagScope,
    val tenantId: UUID? = null,           // For TENANT scope
    val plan: TenantPlan? = null,         // For PLAN scope
    val environment: String? = null,      // For ENVIRONMENT scope
    val rolloutPercentage: Int = 100,     // 0-100: percentage of users to enable for
    val metadata: Map<String, Any> = emptyMap(),
    val createdAt: Long = System.currentTimeMillis(),
    val updatedAt: Long = System.currentTimeMillis()
) {
    init {
        require(rolloutPercentage in 0..100) { "Rollout percentage must be between 0 and 100" }
        
        // Validate scope-specific fields
        when (scope) {
            FeatureFlagScope.TENANT -> require(tenantId != null) { "tenantId required for TENANT scope" }
            FeatureFlagScope.PLAN -> require(plan != null) { "plan required for PLAN scope" }
            FeatureFlagScope.ENVIRONMENT -> require(environment != null) { "environment required for ENVIRONMENT scope" }
            FeatureFlagScope.GLOBAL -> {
                require(tenantId == null) { "tenantId must be null for GLOBAL scope" }
                require(plan == null) { "plan must be null for GLOBAL scope" }
                require(environment == null) { "environment must be null for GLOBAL scope" }
            }
        }
    }
}

/**
 * Exception thrown when a feature flag is not found
 */
class FeatureFlagNotFoundException(key: String) : RuntimeException("Feature flag not found: $key")

/**
 * Exception thrown when a feature is not enabled for a tenant
 */
class FeatureNotEnabledException(key: String, tenantId: UUID) : 
    RuntimeException("Feature '$key' is not enabled for tenant $tenantId")
