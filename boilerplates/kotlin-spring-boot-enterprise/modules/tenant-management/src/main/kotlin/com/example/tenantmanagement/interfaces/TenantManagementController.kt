package com.example.tenantmanagement.interfaces

import com.example.tenantmanagement.application.*
import com.example.tenantmanagement.domain.*
import com.example.tenantmanagement.infrastructure.CheckQuota
import com.example.tenantmanagement.infrastructure.RateLimit
import com.example.shared.tenant.TenantContext
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.*
import java.time.YearMonth
import java.util.*

/**
 * REST API for tenant management features
 */
@RestController
@RequestMapping("/api/v1/tenant-management")
class TenantManagementController(
    private val featureFlagService: FeatureFlagService,
    private val usageMeteringService: UsageMeteringService,
    private val quotaEnforcementService: QuotaEnforcementService,
    private val costAllocationService: CostAllocationService,
    private val anomalyDetectionService: AnomalyDetectionService
) {
    
    // ==================== Feature Flags ====================
    
    /**
     * Check if a feature is enabled for the current tenant
     */
    @GetMapping("/features/{flagKey}/enabled")
    @RateLimit
    fun isFeatureEnabled(@PathVariable flagKey: String): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val enabled = featureFlagService.isEnabled(flagKey, tenantId)
        
        return ResponseEntity.ok(mapOf(
            "flag_key" to flagKey,
            "enabled" to enabled,
            "tenant_id" to tenantId.toString()
        ))
    }
    
    /**
     * Get all enabled features for the current tenant
     */
    @GetMapping("/features")
    @RateLimit
    fun getEnabledFeatures(): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val flags = featureFlagService.getEnabledFlags(tenantId)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "features" to flags
        ))
    }
    
    /**
     * Create or update a feature flag (admin only)
     */
    @PostMapping("/features")
    fun createFeatureFlag(@RequestBody request: CreateFeatureFlagRequest): ResponseEntity<Map<String, Any>> {
        val flag = FeatureFlag(
            key = request.key,
            enabled = request.enabled,
            scope = request.scope,
            tenantId = request.tenantId,
            plan = request.plan,
            environment = request.environment,
            rolloutPercentage = request.rolloutPercentage ?: 100,
            metadata = request.metadata ?: emptyMap()
        )
        
        val saved = featureFlagService.createOrUpdateFlag(flag)
        
        return ResponseEntity.ok(mapOf(
            "id" to saved.id.toString(),
            "key" to saved.key,
            "enabled" to saved.enabled,
            "scope" to saved.scope.name,
            "rollout_percentage" to saved.rolloutPercentage
        ))
    }
    
    // ==================== Usage Metering ====================
    
    /**
     * Get current hourly usage for the current tenant
     */
    @GetMapping("/usage/current")
    @RateLimit
    fun getCurrentUsage(): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val usage = usageMeteringService.getCurrentHourlyUsage(tenantId)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "period" to "current_hour",
            "metrics" to usage.mapKeys { it.key.name }
        ))
    }
    
    /**
     * Get aggregated usage for a period
     */
    @GetMapping("/usage/{year}/{month}")
    @RateLimit
    fun getAggregatedUsage(
        @PathVariable year: Int,
        @PathVariable month: Int
    ): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val period = YearMonth.of(year, month)
        val usage = usageMeteringService.getAggregatedUsage(tenantId, period)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "period" to period.toString(),
            "api_calls" to usage.apiCalls,
            "storage_bytes" to usage.storageBytes,
            "kafka_messages" to usage.kafkaMessages,
            "compute_seconds" to usage.computeSeconds,
            "network_bytes" to usage.networkBytes
        ))
    }
    
    // ==================== Quotas ====================
    
    /**
     * Get quota usage for the current tenant
     */
    @GetMapping("/quotas")
    @RateLimit
    fun getQuotaUsage(): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val quotas = quotaEnforcementService.getTenantQuotas(tenantId)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "quotas" to quotas.mapKeys { it.key.name }.mapValues { (_, quota) ->
                mapOf(
                    "current" to quota.current,
                    "limit" to quota.limit,
                    "percentage_used" to String.format("%.2f", quota.percentageUsed),
                    "exceeded" to quota.isExceeded,
                    "near_limit" to quota.isNearLimit
                )
            }
        ))
    }
    
    /**
     * Get specific quota usage
     */
    @GetMapping("/quotas/{quotaType}")
    @RateLimit
    fun getQuotaUsageByType(@PathVariable quotaType: String): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val type = QuotaType.valueOf(quotaType)
        val quota = quotaEnforcementService.getQuotaUsage(tenantId, type)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "quota_type" to type.name,
            "current" to quota.current,
            "limit" to quota.limit,
            "percentage_used" to String.format("%.2f", quota.percentageUsed),
            "exceeded" to quota.isExceeded,
            "near_limit" to quota.isNearLimit
        ))
    }
    
    // ==================== Costs ====================
    
    /**
     * Get monthly cost allocation
     */
    @GetMapping("/costs/{year}/{month}")
    @RateLimit
    fun getMonthlyCost(
        @PathVariable year: Int,
        @PathVariable month: Int
    ): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val period = YearMonth.of(year, month)
        val allocation = costAllocationService.calculateMonthlyCost(tenantId, period)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "period" to period.toString(),
            "costs" to allocation.costs.mapKeys { it.key.name }.mapValues { it.value.toPlainString() },
            "total_cost" to allocation.totalCost.toPlainString()
        ))
    }
    
    /**
     * Get cost trend (last 12 months)
     */
    @GetMapping("/costs/trend")
    @RateLimit
    fun getCostTrend(): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val trend = costAllocationService.getCostTrend(tenantId)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "trend" to trend.map { allocation ->
                mapOf(
                    "period" to allocation.period.toString(),
                    "total_cost" to allocation.totalCost.toPlainString(),
                    "costs" to allocation.costs.mapKeys { it.key.name }.mapValues { it.value.toPlainString() }
                )
            }
        ))
    }
    
    // ==================== Anomalies ====================
    
    /**
     * Get recent anomalies
     */
    @GetMapping("/anomalies")
    @RateLimit
    fun getRecentAnomalies(
        @RequestParam(defaultValue = "24") hoursBack: Int
    ): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val anomalies = anomalyDetectionService.getRecentAnomalies(tenantId, hoursBack)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "hours_back" to hoursBack,
            "anomalies" to anomalies.map { anomaly ->
                mapOf(
                    "id" to anomaly.id.toString(),
                    "type" to anomaly.anomalyType,
                    "severity" to anomaly.severity.name,
                    "message" to anomaly.message,
                    "current_value" to anomaly.currentValue,
                    "expected_value" to anomaly.expectedValue,
                    "detected_at" to anomaly.detectedAt,
                    "acknowledged" to anomaly.acknowledged
                )
            }
        ))
    }
    
    /**
     * Get anomaly statistics
     */
    @GetMapping("/anomalies/stats")
    @RateLimit
    fun getAnomalyStats(
        @RequestParam(defaultValue = "30") daysBack: Int
    ): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: return ResponseEntity.badRequest().body(mapOf("error" to "Tenant context not set"))
        
        val stats = anomalyDetectionService.getAnomalyStats(tenantId, daysBack)
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "days_back" to daysBack,
            "stats" to stats
        ))
    }
}

// ==================== Request/Response DTOs ====================

data class CreateFeatureFlagRequest(
    val key: String,
    val enabled: Boolean,
    val scope: FeatureFlagScope,
    val tenantId: UUID? = null,
    val plan: TenantPlan? = null,
    val environment: String? = null,
    val rolloutPercentage: Int? = null,
    val metadata: Map<String, Any>? = null
)
