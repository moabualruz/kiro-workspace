package com.example.tenantmanagement.domain

import java.math.BigDecimal
import java.time.YearMonth
import java.util.*

/**
 * Types of usage metrics that can be tracked
 */
enum class UsageMetricType {
    API_CALL,           // REST/GraphQL API calls
    STORAGE_BYTES,      // Database and object storage
    KAFKA_MESSAGES,     // Event publishing
    COMPUTE_SECONDS,    // Workflow execution time
    NETWORK_BYTES       // Data transfer
}

/**
 * Cost categories for billing
 */
enum class CostCategory {
    DATABASE,
    MESSAGING,
    STORAGE,
    COMPUTE,
    NETWORK
}

/**
 * Quota types for enforcement
 */
enum class QuotaType {
    API_CALLS_PER_HOUR,
    STORAGE_GB,
    MAX_USERS,
    MAX_WORKFLOWS,
    KAFKA_MESSAGES_PER_DAY
}

/**
 * Domain model for usage metrics
 */
data class UsageMetric(
    val id: UUID = UUID.randomUUID(),
    val tenantId: UUID,
    val metricType: UsageMetricType,
    val quantity: Long,
    val timestamp: Long = System.currentTimeMillis(),
    val metadata: Map<String, String> = emptyMap()  // e.g., endpoint, workflow_id
)

/**
 * Aggregated usage for a tenant over a period
 */
data class AggregatedUsage(
    val tenantId: UUID,
    val period: YearMonth,
    val apiCalls: Long = 0,
    val storageBytes: Long = 0,
    val kafkaMessages: Long = 0,
    val computeSeconds: Long = 0,
    val networkBytes: Long = 0
)

/**
 * Tenant quota configuration
 */
data class TenantQuota(
    val id: UUID = UUID.randomUUID(),
    val tenantId: UUID,
    val plan: TenantPlan,
    val limits: Map<QuotaType, Long>,
    val createdAt: Long = System.currentTimeMillis(),
    val updatedAt: Long = System.currentTimeMillis()
)

/**
 * Current quota usage for a tenant
 */
data class QuotaUsage(
    val tenantId: UUID,
    val quotaType: QuotaType,
    val current: Long,
    val limit: Long,
    val percentageUsed: Double = (current.toDouble() / limit.toDouble()) * 100
) {
    val isExceeded: Boolean get() = current >= limit
    val isNearLimit: Boolean get() = percentageUsed >= 80.0
}

/**
 * Cost allocation for a tenant
 */
data class TenantCostAllocation(
    val id: UUID = UUID.randomUUID(),
    val tenantId: UUID,
    val period: YearMonth,
    val costs: Map<CostCategory, BigDecimal>,
    val totalCost: BigDecimal,
    val createdAt: Long = System.currentTimeMillis()
) {
    val costBreakdown: Map<String, String> get() = 
        costs.mapValues { (_, cost) -> cost.toPlainString() }
}

/**
 * Detected anomaly in usage patterns
 */
data class UsageAnomaly(
    val id: UUID = UUID.randomUUID(),
    val tenantId: UUID,
    val anomalyType: String,  // e.g., "spike", "unusual_growth", "high_error_rate"
    val severity: AnomalySeverity,
    val message: String,
    val currentValue: Long,
    val expectedValue: Long,
    val metadata: Map<String, Any> = emptyMap(),
    val detectedAt: Long = System.currentTimeMillis(),
    val acknowledged: Boolean = false,
    val acknowledgedAt: Long? = null
)

/**
 * Severity levels for anomalies
 */
enum class AnomalySeverity {
    LOW,
    MEDIUM,
    HIGH,
    CRITICAL
}

/**
 * Exception thrown when quota is exceeded
 */
class QuotaExceededException(
    tenantId: UUID,
    quotaType: QuotaType,
    current: Long,
    limit: Long
) : RuntimeException(
    "Quota exceeded for tenant $tenantId: $quotaType ($current/$limit)"
)

/**
 * Exception thrown when usage metering fails
 */
class UsageMeteringException(message: String, cause: Throwable? = null) : 
    RuntimeException(message, cause)
