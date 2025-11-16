package com.example.tenantmanagement.application

import com.example.tenantmanagement.domain.*
import org.springframework.stereotype.Service
import java.math.BigDecimal
import java.time.YearMonth
import java.util.*

/**
 * Service for calculating and allocating infrastructure costs to tenants
 * 
 * Cost drivers:
 * - Database: storage and IOPS
 * - Messaging: Kafka topic partitions and throughput
 * - Storage: MinIO usage
 * - Compute: CPU and memory hours
 * - Network: egress bytes
 */
@Service
class CostAllocationService(
    private val usageMeteringService: UsageMeteringService,
    private val costAllocationRepository: CostAllocationRepository
) {
    
    // Cost rates (would be configurable in production)
    private val costRates = mapOf(
        CostCategory.DATABASE to BigDecimal("0.10"),           // $0.10 per GB per month
        CostCategory.MESSAGING to BigDecimal("0.000001"),      // $0.000001 per message
        CostCategory.STORAGE to BigDecimal("0.023"),           // $0.023 per GB per month
        CostCategory.COMPUTE to BigDecimal("0.0416"),          // $0.0416 per CPU-hour
        CostCategory.NETWORK to BigDecimal("0.09")             // $0.09 per GB egress
    )
    
    /**
     * Calculate monthly cost for a tenant
     */
    fun calculateMonthlyCost(tenantId: UUID, period: YearMonth): TenantCostAllocation {
        val usage = usageMeteringService.getAggregatedUsage(tenantId, period)
        
        val costs = mapOf(
            CostCategory.DATABASE to calculateDatabaseCost(usage),
            CostCategory.MESSAGING to calculateMessagingCost(usage),
            CostCategory.STORAGE to calculateStorageCost(usage),
            CostCategory.COMPUTE to calculateComputeCost(usage),
            CostCategory.NETWORK to calculateNetworkCost(usage)
        )
        
        val totalCost = costs.values.fold(BigDecimal.ZERO) { acc, cost -> acc + cost }
        
        return TenantCostAllocation(
            tenantId = tenantId,
            period = period,
            costs = costs,
            totalCost = totalCost
        )
    }
    
    /**
     * Save cost allocation for historical tracking
     */
    fun saveCostAllocation(allocation: TenantCostAllocation): TenantCostAllocation {
        return costAllocationRepository.save(allocation)
    }
    
    /**
     * Get cost allocation for a period
     */
    fun getCostAllocation(tenantId: UUID, period: YearMonth): TenantCostAllocation? {
        return costAllocationRepository.findByTenantIdAndPeriod(tenantId, period)
    }
    
    /**
     * Get cost trend for a tenant (last 12 months)
     */
    fun getCostTrend(tenantId: UUID): List<TenantCostAllocation> {
        val allocations = mutableListOf<TenantCostAllocation>()
        
        for (i in 11 downTo 0) {
            val period = YearMonth.now().minusMonths(i.toLong())
            val allocation = getCostAllocation(tenantId, period)
                ?: calculateMonthlyCost(tenantId, period)
            allocations.add(allocation)
        }
        
        return allocations
    }
    
    /**
     * Calculate database cost
     * Cost = storage (GB) * rate
     */
    private fun calculateDatabaseCost(usage: AggregatedUsage): BigDecimal {
        val storageGb = usage.storageBytes / (1024 * 1024 * 1024)
        return BigDecimal(storageGb) * costRates[CostCategory.DATABASE]!!
    }
    
    /**
     * Calculate messaging cost
     * Cost = messages * rate
     */
    private fun calculateMessagingCost(usage: AggregatedUsage): BigDecimal {
        return BigDecimal(usage.kafkaMessages) * costRates[CostCategory.MESSAGING]!!
    }
    
    /**
     * Calculate storage cost
     * Cost = storage (GB) * rate
     */
    private fun calculateStorageCost(usage: AggregatedUsage): BigDecimal {
        val storageGb = usage.storageBytes / (1024 * 1024 * 1024)
        return BigDecimal(storageGb) * costRates[CostCategory.STORAGE]!!
    }
    
    /**
     * Calculate compute cost
     * Cost = compute hours * rate
     */
    private fun calculateComputeCost(usage: AggregatedUsage): BigDecimal {
        val computeHours = usage.computeSeconds / 3600.0
        return BigDecimal(computeHours) * costRates[CostCategory.COMPUTE]!!
    }
    
    /**
     * Calculate network cost
     * Cost = egress (GB) * rate
     */
    private fun calculateNetworkCost(usage: AggregatedUsage): BigDecimal {
        val egressGb = usage.networkBytes / (1024 * 1024 * 1024)
        return BigDecimal(egressGb) * costRates[CostCategory.NETWORK]!!
    }
    
    /**
     * Update cost rates (for dynamic pricing)
     */
    fun updateCostRate(category: CostCategory, rate: BigDecimal) {
        // In production, this would be persisted to database
        // For now, just update the in-memory map
        (costRates as MutableMap)[category] = rate
    }
}

/**
 * Repository interface for cost allocations
 */
interface CostAllocationRepository {
    fun save(allocation: TenantCostAllocation): TenantCostAllocation
    fun findByTenantIdAndPeriod(tenantId: UUID, period: YearMonth): TenantCostAllocation?
}
