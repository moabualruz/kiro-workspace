package {{PACKAGE_NAME}}.infrastructure.featureflags

import org.springframework.stereotype.Component
import java.util.concurrent.ConcurrentHashMap

/**
 * Feature Flag Annotation
 *
 * Marks a method or class as controlled by a feature flag.
 * When the flag is disabled, the method throws FeatureFlagDisabledException.
 */
@Target(AnnotationTarget.FUNCTION, AnnotationTarget.CLASS)
@Retention(AnnotationRetention.RUNTIME)
annotation class FeatureFlag(
  val name: String,
  val scope: FeatureFlagScope = FeatureFlagScope.GLOBAL,
  val fallbackMethod: String = ""
)

/**
 * Feature Flag Scope
 */
enum class FeatureFlagScope {
  GLOBAL,           // Enabled/disabled for entire system
  TENANT,           // Enabled/disabled per tenant
  PLAN,             // Enabled/disabled per subscription plan
  ENVIRONMENT,      // Enabled/disabled per environment
  USER              // Enabled/disabled per user
}

/**
 * Feature Flag Service
 *
 * Manages feature flags with support for multiple scopes and rollout strategies.
 */
@Component
class FeatureFlagService(
  private val featureFlagRepository: FeatureFlagRepository,
  private val tenantContext: TenantContext
) {

  private val cache = ConcurrentHashMap<String, FeatureFlagState>()

  /**
   * Check if feature is enabled
   */
  fun isEnabled(flagName: String): Boolean {
    return isEnabled(flagName, FeatureFlagScope.GLOBAL)
  }

  /**
   * Check if feature is enabled for scope
   */
  fun isEnabled(flagName: String, scope: FeatureFlagScope): Boolean {
    val cacheKey = "$flagName:$scope"

    // Check cache first
    val cached = cache[cacheKey]
    if (cached != null && !cached.isExpired()) {
      return cached.enabled
    }

    // Fetch from repository
    val flag = when (scope) {
      FeatureFlagScope.GLOBAL -> featureFlagRepository.findGlobal(flagName)
      FeatureFlagScope.TENANT -> featureFlagRepository.findForTenant(flagName, tenantContext.getCurrentTenantId())
      FeatureFlagScope.PLAN -> featureFlagRepository.findForPlan(flagName, tenantContext.getCurrentPlan())
      FeatureFlagScope.ENVIRONMENT -> featureFlagRepository.findForEnvironment(flagName, getEnvironment())
      FeatureFlagScope.USER -> featureFlagRepository.findForUser(flagName, tenantContext.getCurrentUserId())
    }

    val enabled = flag?.isEnabled(tenantContext.getCurrentUserId()) ?: false

    // Cache result
    cache[cacheKey] = FeatureFlagState(enabled, System.currentTimeMillis())

    return enabled
  }

  /**
   * Enable feature globally
   */
  fun enableGlobal(flagName: String) {
    featureFlagRepository.saveGlobal(FeatureFlagEntity(flagName, true, FeatureFlagScope.GLOBAL))
    invalidateCache(flagName)
  }

  /**
   * Disable feature globally
   */
  fun disableGlobal(flagName: String) {
    featureFlagRepository.saveGlobal(FeatureFlagEntity(flagName, false, FeatureFlagScope.GLOBAL))
    invalidateCache(flagName)
  }

  /**
   * Enable feature for tenant
   */
  fun enableForTenant(flagName: String, tenantId: String) {
    featureFlagRepository.saveForTenant(FeatureFlagEntity(flagName, true, FeatureFlagScope.TENANT, tenantId))
    invalidateCache(flagName)
  }

  /**
   * Disable feature for tenant
   */
  fun disableForTenant(flagName: String, tenantId: String) {
    featureFlagRepository.saveForTenant(FeatureFlagEntity(flagName, false, FeatureFlagScope.TENANT, tenantId))
    invalidateCache(flagName)
  }

  /**
   * Enable feature for user
   */
  fun enableForUser(flagName: String, userId: String) {
    featureFlagRepository.saveForUser(FeatureFlagEntity(flagName, true, FeatureFlagScope.USER, userId = userId))
    invalidateCache(flagName)
  }

  /**
   * Disable feature for user
   */
  fun disableForUser(flagName: String, userId: String) {
    featureFlagRepository.saveForUser(FeatureFlagEntity(flagName, false, FeatureFlagScope.USER, userId = userId))
    invalidateCache(flagName)
  }

  /**
   * Set rollout percentage (0-100)
   */
  fun setRolloutPercentage(flagName: String, percentage: Int) {
    require(percentage in 0..100) { "Percentage must be between 0 and 100" }
    featureFlagRepository.setRolloutPercentage(flagName, percentage)
    invalidateCache(flagName)
  }

  /**
   * Get rollout percentage
   */
  fun getRolloutPercentage(flagName: String): Int {
    return featureFlagRepository.getRolloutPercentage(flagName)
  }

  /**
   * Get feature flag metrics
   */
  fun getMetrics(flagName: String): FeatureFlagMetrics {
    return featureFlagRepository.getMetrics(flagName)
  }

  /**
   * Invalidate cache for flag
   */
  private fun invalidateCache(flagName: String) {
    cache.keys.removeIf { it.startsWith("$flagName:") }
  }

  /**
   * Get current environment
   */
  private fun getEnvironment(): String {
    return System.getenv("ENVIRONMENT") ?: "production"
  }
}

/**
 * Feature Flag State (cached)
 */
data class FeatureFlagState(
  val enabled: Boolean,
  val cachedAt: Long,
  val ttlMs: Long = 60000 // 1 minute TTL
) {
  fun isExpired(): Boolean = System.currentTimeMillis() - cachedAt > ttlMs
}

/**
 * Feature Flag Entity
 */
data class FeatureFlagEntity(
  val name: String,
  val enabled: Boolean,
  val scope: FeatureFlagScope,
  val tenantId: String? = null,
  val plan: String? = null,
  val userId: String? = null,
  val rolloutPercentage: Int = 100,
  val createdAt: Long = System.currentTimeMillis(),
  val updatedAt: Long = System.currentTimeMillis()
) {
  fun isEnabled(userId: String?): Boolean {
    if (!enabled) return false

    // Check rollout percentage
    if (rolloutPercentage < 100) {
      val hash = (userId ?: "").hashCode()
      val userPercentage = Math.abs(hash % 100)
      return userPercentage < rolloutPercentage
    }

    return true
  }
}

/**
 * Feature Flag Metrics
 */
data class FeatureFlagMetrics(
  val flagName: String,
  val enabledCount: Long,
  val disabledCount: Long,
  val rolloutPercentage: Int,
  val lastUpdated: Long
)

/**
 * Feature Flag Repository Interface
 */
interface FeatureFlagRepository {
  fun findGlobal(flagName: String): FeatureFlagEntity?
  fun findForTenant(flagName: String, tenantId: String): FeatureFlagEntity?
  fun findForPlan(flagName: String, plan: String): FeatureFlagEntity?
  fun findForEnvironment(flagName: String, environment: String): FeatureFlagEntity?
  fun findForUser(flagName: String, userId: String): FeatureFlagEntity?

  fun saveGlobal(flag: FeatureFlagEntity)
  fun saveForTenant(flag: FeatureFlagEntity)
  fun saveForPlan(flag: FeatureFlagEntity)
  fun saveForEnvironment(flag: FeatureFlagEntity)
  fun saveForUser(flag: FeatureFlagEntity)

  fun setRolloutPercentage(flagName: String, percentage: Int)
  fun getRolloutPercentage(flagName: String): Int

  fun getMetrics(flagName: String): FeatureFlagMetrics
}

/**
 * Tenant Context Interface
 */
interface TenantContext {
  fun getCurrentTenantId(): String
  fun getCurrentUserId(): String
  fun getCurrentPlan(): String
}

/**
 * Feature Flag Disabled Exception
 */
class FeatureFlagDisabledException(
  val flagName: String
) : RuntimeException("Feature flag '$flagName' is disabled")
