package com.example.tenantmanagement.application

import com.example.tenantmanagement.domain.*
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Tags
import org.springframework.data.redis.core.RedisTemplate
import org.springframework.scheduling.annotation.Async
import org.springframework.stereotype.Service
import java.time.YearMonth
import java.util.*
import java.util.concurrent.TimeUnit

/**
 * Service for tracking and aggregating tenant usage metrics
 * 
 * Metrics are tracked in real-time via Prometheus and aggregated
 * periodically for billing and quota enforcement
 */
@Service
class UsageMeteringService(
    private val usageMetricRepository: UsageMetricRepository,
    private val aggregatedUsageRepository: AggregatedUsageRepository,
    private val meterRegistry: MeterRegistry,
    private val redisTemplate: RedisTemplate<String, Long>
) {
    
    /**
     * Record an API call for a tenant
     */
    fun recordApiCall(tenantId: UUID, endpoint: String) {
        recordUsage(
            tenantId = tenantId,
            metricType = UsageMetricType.API_CALL,
            quantity = 1,
            metadata = mapOf("endpoint" to endpoint)
        )
    }
    
    /**
     * Record storage usage
     */
    fun recordStorageUsage(tenantId: UUID, bytes: Long) {
        recordUsage(
            tenantId = tenantId,
            metricType = UsageMetricType.STORAGE_BYTES,
            quantity = bytes,
            metadata = emptyMap()
        )
    }
    
    /**
     * Record Kafka message publishing
     */
    fun recordKafkaMessage(tenantId: UUID, topic: String) {
        recordUsage(
            tenantId = tenantId,
            metricType = UsageMetricType.KAFKA_MESSAGES,
            quantity = 1,
            metadata = mapOf("topic" to topic)
        )
    }
    
    /**
     * Record compute time (workflow execution, etc.)
     */
    fun recordComputeTime(tenantId: UUID, seconds: Long, workflowId: String? = null) {
        recordUsage(
            tenantId = tenantId,
            metricType = UsageMetricType.COMPUTE_SECONDS,
            quantity = seconds,
            metadata = workflowId?.let { mapOf("workflow_id" to it) } ?: emptyMap()
        )
    }
    
    /**
     * Record network data transfer
     */
    fun recordNetworkTransfer(tenantId: UUID, bytes: Long) {
        recordUsage(
            tenantId = tenantId,
            metricType = UsageMetricType.NETWORK_BYTES,
            quantity = bytes,
            metadata = emptyMap()
        )
    }
    
    /**
     * Generic method to record usage
     */
    @Async
    fun recordUsage(
        tenantId: UUID,
        metricType: UsageMetricType,
        quantity: Long,
        metadata: Map<String, String> = emptyMap()
    ) {
        try {
            // Record in Prometheus
            meterRegistry.counter(
                "usage.metric",
                Tags.of(
                    "tenant_id", tenantId.toString(),
                    "metric_type", metricType.name
                )
            ).increment(quantity.toDouble())
            
            // Record in Redis for real-time aggregation
            val redisKey = "usage:${tenantId}:${metricType}:${System.currentTimeMillis() / 3600000}"
            redisTemplate.opsForValue().increment(redisKey, quantity)
            redisTemplate.expire(redisKey, 24, TimeUnit.HOURS)
            
            // Async write to database for historical tracking
            val metric = UsageMetric(
                tenantId = tenantId,
                metricType = metricType,
                quantity = quantity,
                metadata = metadata
            )
            usageMetricRepository.save(metric)
        } catch (e: Exception) {
            throw UsageMeteringException("Failed to record usage metric", e)
        }
    }
    
    /**
     * Get current usage for a tenant in the current hour
     */
    fun getCurrentHourlyUsage(tenantId: UUID): Map<UsageMetricType, Long> {
        val result = mutableMapOf<UsageMetricType, Long>()
        
        UsageMetricType.values().forEach { metricType ->
            val redisKey = "usage:${tenantId}:${metricType}:${System.currentTimeMillis() / 3600000}"
            val value = redisTemplate.opsForValue().get(redisKey) ?: 0L
            result[metricType] = value
        }
        
        return result
    }
    
    /**
     * Get aggregated usage for a period
     */
    fun getAggregatedUsage(tenantId: UUID, period: YearMonth): AggregatedUsage {
        return aggregatedUsageRepository.findByTenantIdAndPeriod(tenantId, period)
            ?: AggregatedUsage(tenantId = tenantId, period = period)
    }
    
    /**
     * Get recent usage for anomaly detection
     */
    fun getRecentUsage(tenantId: UUID, durationMinutes: Int = 60): Map<UsageMetricType, Long> {
        val now = System.currentTimeMillis()
        val startTime = now - (durationMinutes * 60 * 1000)
        
        return usageMetricRepository.findByTenantIdAndTimestampAfter(tenantId, startTime)
            .groupBy { it.metricType }
            .mapValues { (_, metrics) -> metrics.sumOf { it.quantity } }
    }
    
    /**
     * Get average usage for a tenant (for anomaly detection baseline)
     */
    fun getAverageUsage(tenantId: UUID, daysBack: Int = 7): Map<UsageMetricType, Long> {
        val metrics = usageMetricRepository.findByTenantIdAndTimestampAfter(
            tenantId,
            System.currentTimeMillis() - (daysBack * 24 * 60 * 60 * 1000)
        )
        
        val grouped = metrics.groupBy { it.metricType }
            .mapValues { (_, items) -> items.sumOf { it.quantity } }
        
        return grouped.mapValues { (_, total) -> total / daysBack }
    }
}

/**
 * Repository interface for usage metrics
 */
interface UsageMetricRepository {
    fun save(metric: UsageMetric): UsageMetric
    fun findByTenantIdAndTimestampAfter(tenantId: UUID, timestamp: Long): List<UsageMetric>
}

/**
 * Repository interface for aggregated usage
 */
interface AggregatedUsageRepository {
    fun save(usage: AggregatedUsage): AggregatedUsage
    fun findByTenantIdAndPeriod(tenantId: UUID, period: YearMonth): AggregatedUsage?
}
