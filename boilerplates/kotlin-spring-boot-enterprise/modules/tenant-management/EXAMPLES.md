# Tenant Management Examples

This document provides practical examples of using the tenant management module.

## Feature Flags Examples

### Example 1: Gradual Feature Rollout

Roll out a new analytics feature gradually to users.

```kotlin
@Service
class AnalyticsService(
    private val featureFlagService: FeatureFlagService,
    private val analyticsRepository: AnalyticsRepository
) {
    
    fun getAnalytics(tenantId: UUID, userId: UUID): Analytics {
        return if (featureFlagService.isEnabled("feature.analytics.v2", tenantId, userId)) {
            // New analytics engine
            getAnalyticsV2(tenantId)
        } else {
            // Legacy analytics
            getAnalyticsV1(tenantId)
        }
    }
}

// Setup: Create feature flag with gradual rollout
fun setupAnalyticsRollout() {
    val flag = FeatureFlag(
        key = "feature.analytics.v2",
        enabled = true,
        scope = FeatureFlagScope.GLOBAL,
        rolloutPercentage = 10  // Start with 10%
    )
    featureFlagService.createOrUpdateFlag(flag)
    
    // Day 2: Increase to 25%
    // Day 3: Increase to 50%
    // Day 4: Increase to 100%
}
```

### Example 2: Plan-Based Features

Enable advanced features only for enterprise plan.

```kotlin
@Service
class ReportingService(
    private val featureFlagService: FeatureFlagService,
    private val reportRepository: ReportRepository
) {
    
    fun generateReport(tenantId: UUID, reportType: String): Report {
        val isAdvancedReport = reportType in listOf("predictive", "custom", "ml-powered")
        
        if (isAdvancedReport && !featureFlagService.isEnabled("feature.reporting.advanced", tenantId)) {
            throw FeatureNotEnabledException("Advanced reporting requires Enterprise plan")
        }
        
        return reportRepository.generate(reportType)
    }
}

// Setup: Create plan-based feature flag
fun setupAdvancedReporting() {
    val flag = FeatureFlag(
        key = "feature.reporting.advanced",
        enabled = true,
        scope = FeatureFlagScope.PLAN,
        plan = TenantPlan.ENTERPRISE
    )
    featureFlagService.createOrUpdateFlag(flag)
}
```

### Example 3: Early Access for Specific Tenant

Give early access to a new feature for a specific customer.

```kotlin
@Service
class WorkflowService(
    private val featureFlagService: FeatureFlagService,
    private val workflowEngine: WorkflowEngine
) {
    
    fun executeWorkflow(tenantId: UUID, workflowId: String): WorkflowResult {
        val useNewEngine = featureFlagService.isEnabled("feature.workflow.new-engine", tenantId)
        
        return if (useNewEngine) {
            workflowEngine.executeWithNewEngine(workflowId)
        } else {
            workflowEngine.executeWithLegacyEngine(workflowId)
        }
    }
}

// Setup: Create tenant-specific feature flag
fun setupEarlyAccessForCustomer(customerId: UUID) {
    val flag = FeatureFlag(
        key = "feature.workflow.new-engine",
        enabled = true,
        scope = FeatureFlagScope.TENANT,
        tenantId = customerId
    )
    featureFlagService.createOrUpdateFlag(flag)
}
```

## Usage Metering Examples

### Example 1: Track API Usage

Record API calls for quota enforcement and billing.

```kotlin
@RestController
@RequestMapping("/api/v1/data")
class DataController(
    private val usageMeteringService: UsageMeteringService,
    private val dataService: DataService
) {
    
    @PostMapping
    @CheckQuota(type = QuotaType.API_CALLS_PER_HOUR)
    fun createData(@RequestBody data: Data): ResponseEntity<Data> {
        val tenantId = TenantContext.getCurrentTenantId()
        
        // Record API call
        usageMeteringService.recordApiCall(tenantId, "/api/v1/data")
        
        // Process request
        val result = dataService.create(data)
        
        // Record storage usage
        usageMeteringService.recordStorageUsage(tenantId, result.sizeInBytes)
        
        return ResponseEntity.ok(result)
    }
}
```

### Example 2: Track Workflow Execution Time

Record compute time for workflow execution.

```kotlin
@Service
class WorkflowExecutionService(
    private val usageMeteringService: UsageMeteringService,
    private val workflowEngine: WorkflowEngine
) {
    
    fun executeWorkflow(tenantId: UUID, workflowId: String): WorkflowResult {
        val startTime = System.currentTimeMillis()
        
        try {
            return workflowEngine.execute(workflowId)
        } finally {
            val executionTimeSeconds = (System.currentTimeMillis() - startTime) / 1000
            usageMeteringService.recordComputeTime(
                tenantId = tenantId,
                seconds = executionTimeSeconds,
                workflowId = workflowId
            )
        }
    }
}
```

### Example 3: Track Event Publishing

Record Kafka messages for billing.

```kotlin
@Service
class EventPublishingService(
    private val usageMeteringService: UsageMeteringService,
    private val kafkaTemplate: KafkaTemplate<String, String>
) {
    
    fun publishEvent(tenantId: UUID, topic: String, event: DomainEvent) {
        // Publish to Kafka
        kafkaTemplate.send(topic, event.toJson())
        
        // Record usage
        usageMeteringService.recordKafkaMessage(tenantId, topic)
    }
}
```

## Quota Enforcement Examples

### Example 1: Automatic Quota Checking

Use annotation for automatic quota enforcement.

```kotlin
@RestController
@RequestMapping("/api/v1/reports")
class ReportController(
    private val reportService: ReportService
) {
    
    @PostMapping
    @CheckQuota(type = QuotaType.API_CALLS_PER_HOUR)
    fun generateReport(@RequestBody request: ReportRequest): ResponseEntity<Report> {
        val report = reportService.generate(request)
        return ResponseEntity.ok(report)
    }
}
```

### Example 2: Manual Quota Checking

Manually check quota before expensive operation.

```kotlin
@Service
class StorageService(
    private val quotaEnforcementService: QuotaEnforcementService,
    private val storageRepository: StorageRepository
) {
    
    fun uploadFile(tenantId: UUID, file: File): StorageResult {
        // Check storage quota
        val quotaUsage = quotaEnforcementService.getQuotaUsage(tenantId, QuotaType.STORAGE_GB)
        
        if (quotaUsage.isExceeded) {
            throw QuotaExceededException(
                tenantId = tenantId,
                quotaType = QuotaType.STORAGE_GB,
                current = quotaUsage.current,
                limit = quotaUsage.limit
            )
        }
        
        if (quotaUsage.isNearLimit) {
            // Send warning to tenant
            notifyTenantOfQuotaWarning(tenantId, quotaUsage)
        }
        
        return storageRepository.upload(file)
    }
}
```

### Example 3: Rate Limiting

Use rate limiting for API endpoints.

```kotlin
@RestController
@RequestMapping("/api/v1/search")
class SearchController(
    private val searchService: SearchService
) {
    
    @GetMapping
    @RateLimit
    fun search(@RequestParam query: String): ResponseEntity<SearchResults> {
        val results = searchService.search(query)
        return ResponseEntity.ok(results)
    }
}
```

## Cost Allocation Examples

### Example 1: Calculate Monthly Bill

Calculate and display monthly costs to tenant.

```kotlin
@Service
class BillingService(
    private val costAllocationService: CostAllocationService,
    private val invoiceRepository: InvoiceRepository
) {
    
    fun generateMonthlyInvoice(tenantId: UUID, period: YearMonth): Invoice {
        // Calculate costs
        val allocation = costAllocationService.calculateMonthlyCost(tenantId, period)
        
        // Create invoice
        val invoice = Invoice(
            tenantId = tenantId,
            period = period,
            subtotal = allocation.totalCost,
            tax = allocation.totalCost * BigDecimal("0.10"),
            total = allocation.totalCost * BigDecimal("1.10"),
            lineItems = allocation.costs.map { (category, cost) ->
                InvoiceLineItem(
                    description = category.name,
                    amount = cost
                )
            }
        )
        
        return invoiceRepository.save(invoice)
    }
}
```

### Example 2: Show Cost Breakdown

Display cost breakdown to tenant in dashboard.

```kotlin
@RestController
@RequestMapping("/api/v1/billing")
class BillingController(
    private val costAllocationService: CostAllocationService
) {
    
    @GetMapping("/costs/current-month")
    fun getCurrentMonthCosts(): ResponseEntity<Map<String, Any>> {
        val tenantId = TenantContext.getCurrentTenantId()
        val period = YearMonth.now()
        
        val allocation = costAllocationService.calculateMonthlyCost(tenantId, period)
        
        return ResponseEntity.ok(mapOf(
            "period" to period.toString(),
            "total_cost" to allocation.totalCost.toPlainString(),
            "breakdown" to allocation.costs.mapKeys { it.key.name }
                .mapValues { it.value.toPlainString() },
            "trend" to costAllocationService.getCostTrend(tenantId)
                .map { it.totalCost.toPlainString() }
        ))
    }
}
```

### Example 3: Forecast Costs

Predict future costs based on current usage.

```kotlin
@Service
class CostForecastingService(
    private val costAllocationService: CostAllocationService,
    private val usageMeteringService: UsageMeteringService
) {
    
    fun forecastNextMonth(tenantId: UUID): BigDecimal {
        // Get current month costs
        val currentMonth = costAllocationService.calculateMonthlyCost(
            tenantId,
            YearMonth.now()
        )
        
        // Get last 3 months trend
        val trend = costAllocationService.getCostTrend(tenantId)
            .takeLast(3)
            .map { it.totalCost }
        
        // Calculate average growth rate
        val growthRate = if (trend.size >= 2) {
            (trend.last() - trend.first()) / trend.first()
        } else {
            BigDecimal.ZERO
        }
        
        // Forecast next month
        return currentMonth.totalCost * (BigDecimal.ONE + growthRate)
    }
}
```

## Anomaly Detection Examples

### Example 1: Monitor for Spikes

Detect and alert on unusual usage spikes.

```kotlin
@Service
class UsageMonitoringService(
    private val anomalyDetectionService: AnomalyDetectionService,
    private val alertService: AlertService
) {
    
    @Scheduled(fixedRate = 300000)  // Every 5 minutes
    fun monitorUsageAnomalies() {
        val tenants = tenantRepository.findAll()
        
        tenants.forEach { tenant ->
            val anomalies = anomalyDetectionService.getRecentAnomalies(tenant.id, hoursBack = 1)
            
            anomalies.filter { !it.acknowledged }.forEach { anomaly ->
                when (anomaly.severity) {
                    AnomalySeverity.CRITICAL -> {
                        // Page on-call engineer
                        alertService.sendCriticalAlert(anomaly)
                    }
                    AnomalySeverity.HIGH -> {
                        // Send email to ops team
                        alertService.sendHighAlert(anomaly)
                    }
                    else -> {
                        // Log for review
                        logger.warn("Anomaly detected: ${anomaly.message}")
                    }
                }
            }
        }
    }
}
```

### Example 2: Auto-Remediation

Automatically take action when anomalies are detected.

```kotlin
@Service
class AutoRemediationService(
    private val anomalyDetectionService: AnomalyDetectionService,
    private val quotaEnforcementService: QuotaEnforcementService,
    private val featureFlagService: FeatureFlagService
) {
    
    @Scheduled(fixedRate = 60000)  // Every minute
    fun autoRemediate() {
        val anomalies = anomalyDetectionService.getRecentAnomalies(
            tenantId = null,  // All tenants
            hoursBack = 1
        )
        
        anomalies.filter { !it.acknowledged }.forEach { anomaly ->
            when (anomaly.anomalyType) {
                "api_call_spike" -> {
                    // Enable rate limiting
                    enableRateLimiting(anomaly.tenantId)
                    anomalyDetectionService.acknowledgeAnomaly(anomaly.id)
                }
                "storage_growth" -> {
                    // Reduce quota temporarily
                    reduceStorageQuota(anomaly.tenantId)
                    anomalyDetectionService.acknowledgeAnomaly(anomaly.id)
                }
                "high_error_rate" -> {
                    // Disable problematic feature
                    disableProblematicFeature(anomaly.tenantId)
                    anomalyDetectionService.acknowledgeAnomaly(anomaly.id)
                }
            }
        }
    }
    
    private fun enableRateLimiting(tenantId: UUID) {
        // Reduce API call quota temporarily
        quotaEnforcementService.updateQuota(
            tenantId = tenantId,
            quotaType = QuotaType.API_CALLS_PER_HOUR,
            newLimit = 100  // Reduced from 1000
        )
    }
    
    private fun reduceStorageQuota(tenantId: UUID) {
        quotaEnforcementService.updateQuota(
            tenantId = tenantId,
            quotaType = QuotaType.STORAGE_GB,
            newLimit = 10  // Reduced from 100
        )
    }
    
    private fun disableProblematicFeature(tenantId: UUID) {
        featureFlagService.deleteFlag("feature.problematic", tenantId)
    }
}
```

### Example 3: Anomaly Dashboard

Display anomalies in a dashboard.

```kotlin
@RestController
@RequestMapping("/api/v1/admin/anomalies")
class AnomalyDashboardController(
    private val anomalyDetectionService: AnomalyDetectionService
) {
    
    @GetMapping
    fun getAnomalies(
        @RequestParam(defaultValue = "24") hoursBack: Int
    ): ResponseEntity<Map<String, Any>> {
        val anomalies = anomalyDetectionService.getRecentAnomalies(
            tenantId = null,  // All tenants
            hoursBack = hoursBack
        )
        
        val stats = anomalies.groupingBy { it.severity }.eachCount()
        
        return ResponseEntity.ok(mapOf(
            "total_anomalies" to anomalies.size,
            "by_severity" to stats,
            "anomalies" to anomalies.map { anomaly ->
                mapOf(
                    "id" to anomaly.id.toString(),
                    "tenant_id" to anomaly.tenantId.toString(),
                    "type" to anomaly.anomalyType,
                    "severity" to anomaly.severity.name,
                    "message" to anomaly.message,
                    "detected_at" to anomaly.detectedAt,
                    "acknowledged" to anomaly.acknowledged
                )
            }
        ))
    }
}
```

## Integration Examples

### Example 1: Complete Workflow

Combine all features in a complete workflow.

```kotlin
@Service
class CompleteWorkflowService(
    private val featureFlagService: FeatureFlagService,
    private val usageMeteringService: UsageMeteringService,
    private val quotaEnforcementService: QuotaEnforcementService,
    private val costAllocationService: CostAllocationService
) {
    
    @CheckQuota(type = QuotaType.API_CALLS_PER_HOUR)
    fun processRequest(tenantId: UUID, userId: UUID, request: Request): Response {
        // 1. Check if feature is enabled
        if (!featureFlagService.isEnabled("feature.advanced-processing", tenantId, userId)) {
            throw FeatureNotEnabledException("Advanced processing not available")
        }
        
        // 2. Record API call
        usageMeteringService.recordApiCall(tenantId, "/api/process")
        
        // 3. Process request
        val result = processRequestInternal(request)
        
        // 4. Record storage usage
        usageMeteringService.recordStorageUsage(tenantId, result.sizeInBytes)
        
        // 5. Check quota usage
        val quotaUsage = quotaEnforcementService.getQuotaUsage(
            tenantId,
            QuotaType.API_CALLS_PER_HOUR
        )
        
        if (quotaUsage.isNearLimit) {
            // Warn tenant
            logger.warn("Tenant $tenantId is near API quota limit")
        }
        
        return result
    }
}
```

### Example 2: Multi-Tenant Dashboard

Show all tenant management data in one dashboard.

```kotlin
@RestController
@RequestMapping("/api/v1/admin/dashboard")
class AdminDashboardController(
    private val featureFlagService: FeatureFlagService,
    private val usageMeteringService: UsageMeteringService,
    private val quotaEnforcementService: QuotaEnforcementService,
    private val costAllocationService: CostAllocationService,
    private val anomalyDetectionService: AnomalyDetectionService
) {
    
    @GetMapping("/tenant/{tenantId}")
    fun getTenantDashboard(@PathVariable tenantId: UUID): ResponseEntity<Map<String, Any>> {
        val period = YearMonth.now()
        
        return ResponseEntity.ok(mapOf(
            "tenant_id" to tenantId.toString(),
            "features" to featureFlagService.getEnabledFlags(tenantId),
            "usage" to usageMeteringService.getAggregatedUsage(tenantId, period),
            "quotas" to quotaEnforcementService.getTenantQuotas(tenantId),
            "costs" to costAllocationService.calculateMonthlyCost(tenantId, period),
            "anomalies" to anomalyDetectionService.getRecentAnomalies(tenantId, 24),
            "anomaly_stats" to anomalyDetectionService.getAnomalyStats(tenantId, 30)
        ))
    }
}
```

## Testing Examples

### Example 1: Test Feature Flag

```kotlin
@SpringBootTest
class FeatureFlagServiceTest {
    
    @Test
    fun testFeatureFlagRollout() {
        val tenantId = UUID.randomUUID()
        
        val flag = FeatureFlag(
            key = "test.feature",
            enabled = true,
            scope = FeatureFlagScope.GLOBAL,
            rolloutPercentage = 50
        )
        featureFlagService.createOrUpdateFlag(flag)
        
        // Test that ~50% of users get the feature
        val enabledCount = (1..1000).count { _ ->
            featureFlagService.isEnabled("test.feature", tenantId, UUID.randomUUID())
        }
        
        assertTrue(enabledCount in 400..600)
    }
}
```

### Example 2: Test Quota Enforcement

```kotlin
@SpringBootTest
class QuotaEnforcementTest {
    
    @Test
    fun testQuotaExceeded() {
        val tenantId = UUID.randomUUID()
        
        // Record usage up to limit
        repeat(1000) {
            usageMeteringService.recordApiCall(tenantId, "/api/data")
        }
        
        // Next call should fail
        assertThrows<QuotaExceededException> {
            quotaEnforcementService.enforceQuota(tenantId, QuotaType.API_CALLS_PER_HOUR)
        }
    }
}
```

### Example 3: Test Cost Calculation

```kotlin
@SpringBootTest
class CostAllocationTest {
    
    @Test
    fun testMonthlyCostCalculation() {
        val tenantId = UUID.randomUUID()
        val period = YearMonth.now()
        
        // Record usage
        usageMeteringService.recordStorageUsage(tenantId, 1024 * 1024 * 1024)  // 1 GB
        
        // Calculate cost
        val allocation = costAllocationService.calculateMonthlyCost(tenantId, period)
        
        assertTrue(allocation.totalCost > BigDecimal.ZERO)
    }
}
```
