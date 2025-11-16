package {{PACKAGE_NAME}}.infrastructure.metering

import org.springframework.stereotype.Component
import java.time.LocalDateTime
import java.util.concurrent.ConcurrentHashMap

/**
 * Record Usage Annotation
 *
 * Marks a method to automatically record usage metrics.
 * Usage is recorded before method execution.
 */
@Target(AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.RUNTIME)
annotation class RecordUsage(
  val metricType: MetricType,
  val unit: String = "count",
  val weight: Int = 1
)

/**
 * Check Quota Annotation
 *
 * Validates that usage is within quota before method execution.
 * Throws QuotaExceededException if quota is exceeded.
 */
@Target(AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.RUNTIME)
annotation class CheckQuota(
  val metricType: MetricType,
  val limit: Long
)

/**
 * Rate Limit Annotation
 *
 * Limits requests per time period.
 * Throws RateLimitExceededException if limit is exceeded.
 */
@Target(AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.RUNTIME)
annotation class RateLimit(
  val requestsPerMinute: Int = 60,
  val requestsPerHour: Int = 3600,
  val requestsPerDay: Int = 86400
)

/**
 * Metric Type
 */
enum class MetricType(val category: String, val costPerUnit: Double) {
  API_CALLS("api_calls", 0.001),
  STORAGE("storage", 0.023),  // per GB per month
  EVENTS("events", 0.0001),
  COMPUTE("compute", 0.0001)  // per millisecond
}

/**
 * Usage Metering Service
 *
 * Records and aggregates usage metrics for billing and quota enforcement.
 */
@Component
class UsageMeteringService(
  private val usageRepository: UsageRepository,
  private val tenantContext: TenantContext
) {

  private val cache = ConcurrentHashMap<String, UsageMetric>()

  /**
   * Record usage
   */
  fun recordUsage(
    metricType: MetricType,
    quantity: Long = 1,
    unit: String = "count"
  ) {
    val tenantId = tenantContext.getCurrentTenantId()
    val userId = tenantContext.getCurrentUserId()

    val usage = UsageRecord(
      tenantId = tenantId,
      userId = userId,
      metricType = metricType,
      quantity = quantity,
      unit = unit,
      cost = quantity * metricType.costPerUnit,
      recordedAt = LocalDateTime.now()
    )

    usageRepository.save(usage)

    // Update cache
    val cacheKey = "$tenantId:${metricType.name}"
    cache.compute(cacheKey) { _, existing ->
      if (existing != null) {
        existing.copy(
          totalQuantity = existing.totalQuantity + quantity,
          totalCost = existing.totalCost + usage.cost
        )
      } else {
        UsageMetric(
          tenantId = tenantId,
          metricType = metricType,
          totalQuantity = quantity,
          totalCost = usage.cost,
          recordCount = 1
        )
      }
    }
  }

  /**
   * Get current usage for metric
   */
  fun getCurrentUsage(metricType: MetricType): Long {
    val tenantId = tenantContext.getCurrentTenantId()
    val cacheKey = "$tenantId:${metricType.name}"

    return cache[cacheKey]?.totalQuantity
      ?: usageRepository.getCurrentMonthUsage(tenantId, metricType)
  }

  /**
   * Get current month cost
   */
  fun getCurrentMonthCost(tenantId: String): Double {
    return MetricType.values().sumOf { metricType ->
      val usage = usageRepository.getCurrentMonthUsage(tenantId, metricType)
      usage * metricType.costPerUnit
    }
  }

  /**
   * Get cost breakdown by category
   */
  fun getCostBreakdown(tenantId: String, month: Int, year: Int): Map<String, Double> {
    return MetricType.values().associate { metricType ->
      val usage = usageRepository.getMonthlyUsage(tenantId, metricType, month, year)
      metricType.category to (usage * metricType.costPerUnit)
    }
  }

  /**
   * Check if quota is exceeded
   */
  fun isQuotaExceeded(metricType: MetricType, limit: Long): Boolean {
    val current = getCurrentUsage(metricType)
    return current >= limit
  }

  /**
   * Get quota remaining
   */
  fun getQuotaRemaining(metricType: MetricType, limit: Long): Long {
    val current = getCurrentUsage(metricType)
    return maxOf(0, limit - current)
  }

  /**
   * Aggregate hourly usage
   */
  fun aggregateHourly() {
    usageRepository.aggregateHourly()
    cache.clear()
  }

  /**
   * Aggregate daily usage
   */
  fun aggregateDaily() {
    usageRepository.aggregateDaily()
    cache.clear()
  }

  /**
   * Aggregate monthly usage
   */
  fun aggregateMonthly() {
    usageRepository.aggregateMonthly()
    cache.clear()
  }

  /**
   * Detect anomalies in usage
   */
  fun detectAnomalies(tenantId: String): List<UsageAnomaly> {
    return MetricType.values().mapNotNull { metricType ->
      val current = getCurrentUsage(metricType)
      val average = usageRepository.getAverageUsage(tenantId, metricType)
      val stdDev = usageRepository.getStdDevUsage(tenantId, metricType)

      val threshold = average + (2 * stdDev)
      if (current > threshold) {
        val deviation = ((current - average) / average * 100).toInt()
        UsageAnomaly(
          metric = metricType.category,
          expected = average.toLong(),
          actual = current,
          deviation = deviation
        )
      } else {
        null
      }
    }
  }

  /**
   * Get usage metrics
   */
  fun getMetrics(tenantId: String): UsageMetrics {
    return UsageMetrics(
      tenantId = tenantId,
      metrics = MetricType.values().associate { metricType ->
        metricType.category to getCurrentUsage(metricType)
      },
      totalCost = getCurrentMonthCost(tenantId),
      recordedAt = LocalDateTime.now()
    )
  }
}

/**
 * Usage Record
 */
data class UsageRecord(
  val tenantId: String,
  val userId: String,
  val metricType: MetricType,
  val quantity: Long,
  val unit: String,
  val cost: Double,
  val recordedAt: LocalDateTime
)

/**
 * Usage Metric (cached)
 */
data class UsageMetric(
  val tenantId: String,
  val metricType: MetricType,
  val totalQuantity: Long,
  val totalCost: Double,
  val recordCount: Int
)

/**
 * Usage Anomaly
 */
data class UsageAnomaly(
  val metric: String,
  val expected: Long,
  val actual: Long,
  val deviation: Int  // percentage
)

/**
 * Usage Metrics
 */
data class UsageMetrics(
  val tenantId: String,
  val metrics: Map<String, Long>,
  val totalCost: Double,
  val recordedAt: LocalDateTime
)

/**
 * Usage Repository Interface
 */
interface UsageRepository {
  fun save(usage: UsageRecord)

  fun getCurrentMonthUsage(tenantId: String, metricType: MetricType): Long
  fun getMonthlyUsage(tenantId: String, metricType: MetricType, month: Int, year: Int): Long
  fun getAverageUsage(tenantId: String, metricType: MetricType): Double
  fun getStdDevUsage(tenantId: String, metricType: MetricType): Double

  fun aggregateHourly()
  fun aggregateDaily()
  fun aggregateMonthly()
}

/**
 * Quota Exceeded Exception
 */
class QuotaExceededException(
  val metricType: MetricType,
  val limit: Long,
  val current: Long
) : RuntimeException("Quota exceeded for ${metricType.category}: $current/$limit")

/**
 * Rate Limit Exceeded Exception
 */
class RateLimitExceededException(
  val requestsPerMinute: Int
) : RuntimeException("Rate limit exceeded: $requestsPerMinute requests per minute")

/**
 * Tenant Context Interface
 */
interface TenantContext {
  fun getCurrentTenantId(): String
  fun getCurrentUserId(): String
}
