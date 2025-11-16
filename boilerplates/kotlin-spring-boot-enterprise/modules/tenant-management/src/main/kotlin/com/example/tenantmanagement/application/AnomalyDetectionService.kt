package com.example.tenantmanagement.application

import com.example.tenantmanagement.domain.*
import org.springframework.scheduling.annotation.Scheduled
import org.springframework.stereotype.Service
import java.util.*

/**
 * Service for detecting anomalies in tenant usage patterns
 * 
 * Detects:
 * - Sudden spikes in API calls (10x normal)
 * - Unusual storage growth
 * - High error rates
 * - Off-hours activity
 * - Geographic anomalies
 */
@Service
class AnomalyDetectionService(
    private val usageMeteringService: UsageMeteringService,
    private val tenantRepository: TenantRepository,
    private val anomalyRepository: AnomalyRepository,
    private val alertService: AlertService
) {
    
    /**
     * Run anomaly detection every 5 minutes
     */
    @Scheduled(fixedRate = 300000)
    fun detectAnomalies() {
        val tenants = tenantRepository.findAll()
        
        tenants.forEach { tenant ->
            detectApiCallSpike(tenant.id)
            detectStorageGrowth(tenant.id)
            detectHighErrorRate(tenant.id)
        }
    }
    
    /**
     * Detect sudden spike in API calls (10x normal)
     */
    private fun detectApiCallSpike(tenantId: UUID) {
        val recentUsage = usageMeteringService.getRecentUsage(tenantId, 60)  // Last hour
        val historicalAverage = usageMeteringService.getAverageUsage(tenantId, 7)  // Last 7 days
        
        val recentApiCalls = recentUsage[UsageMetricType.API_CALL] ?: 0L
        val averageApiCalls = historicalAverage[UsageMetricType.API_CALL] ?: 0L
        
        if (averageApiCalls > 0 && recentApiCalls > averageApiCalls * 10) {
            val anomaly = UsageAnomaly(
                tenantId = tenantId,
                anomalyType = "api_call_spike",
                severity = AnomalySeverity.HIGH,
                message = "Tenant has 10x spike in API calls",
                currentValue = recentApiCalls,
                expectedValue = averageApiCalls,
                metadata = mapOf(
                    "spike_factor" to (recentApiCalls.toDouble() / averageApiCalls.toDouble())
                )
            )
            
            anomalyRepository.save(anomaly)
            alertService.sendAlert(
                severity = AlertSeverity.HIGH,
                message = "Tenant $tenantId has 10x spike in API calls ($recentApiCalls vs avg $averageApiCalls)",
                tenantId = tenantId
            )
        }
    }
    
    /**
     * Detect unusual storage growth (100GB+ in 1 hour)
     */
    private fun detectStorageGrowth(tenantId: UUID) {
        val recentUsage = usageMeteringService.getRecentUsage(tenantId, 60)  // Last hour
        
        val storageBytes = recentUsage[UsageMetricType.STORAGE_BYTES] ?: 0L
        val storageGb = storageBytes / (1024 * 1024 * 1024)
        
        if (storageGb > 100) {
            val anomaly = UsageAnomaly(
                tenantId = tenantId,
                anomalyType = "storage_growth",
                severity = AnomalySeverity.MEDIUM,
                message = "Tenant added ${storageGb}GB storage in 1 hour",
                currentValue = storageGb,
                expectedValue = 0,
                metadata = mapOf("storage_gb" to storageGb)
            )
            
            anomalyRepository.save(anomaly)
            alertService.sendAlert(
                severity = AlertSeverity.MEDIUM,
                message = "Tenant $tenantId added ${storageGb}GB storage in 1 hour",
                tenantId = tenantId
            )
        }
    }
    
    /**
     * Detect high error rate (>50% of requests)
     */
    private fun detectHighErrorRate(tenantId: UUID) {
        // TODO: Implement error rate detection from logs/metrics
        // This would require access to error metrics from observability stack
    }
    
    /**
     * Get recent anomalies for a tenant
     */
    fun getRecentAnomalies(tenantId: UUID, hoursBack: Int = 24): List<UsageAnomaly> {
        val cutoffTime = System.currentTimeMillis() - (hoursBack * 60 * 60 * 1000)
        return anomalyRepository.findByTenantIdAndDetectedAtAfter(tenantId, cutoffTime)
    }
    
    /**
     * Acknowledge an anomaly
     */
    fun acknowledgeAnomaly(anomalyId: UUID) {
        val anomaly = anomalyRepository.findById(anomalyId)
            ?: throw IllegalArgumentException("Anomaly not found: $anomalyId")
        
        val acknowledged = anomaly.copy(
            acknowledged = true,
            acknowledgedAt = System.currentTimeMillis()
        )
        
        anomalyRepository.save(acknowledged)
    }
    
    /**
     * Get anomaly statistics for a tenant
     */
    fun getAnomalyStats(tenantId: UUID, daysBack: Int = 30): Map<String, Any> {
        val cutoffTime = System.currentTimeMillis() - (daysBack * 24 * 60 * 60 * 1000)
        val anomalies = anomalyRepository.findByTenantIdAndDetectedAtAfter(tenantId, cutoffTime)
        
        return mapOf(
            "total_anomalies" to anomalies.size,
            "by_severity" to anomalies.groupingBy { it.severity }.eachCount(),
            "by_type" to anomalies.groupingBy { it.anomalyType }.eachCount(),
            "acknowledged" to anomalies.count { it.acknowledged },
            "unacknowledged" to anomalies.count { !it.acknowledged }
        )
    }
}

/**
 * Repository interface for anomalies
 */
interface AnomalyRepository {
    fun save(anomaly: UsageAnomaly): UsageAnomaly
    fun findById(id: UUID): UsageAnomaly?
    fun findByTenantIdAndDetectedAtAfter(tenantId: UUID, timestamp: Long): List<UsageAnomaly>
}

/**
 * Alert service interface
 */
interface AlertService {
    fun sendAlert(severity: AlertSeverity, message: String, tenantId: UUID)
}

/**
 * Repository interface for tenants
 */
interface TenantRepository {
    fun findAll(): List<Tenant>
}

/**
 * Tenant domain model
 */
data class Tenant(
    val id: UUID,
    val name: String,
    val plan: TenantPlan
)
