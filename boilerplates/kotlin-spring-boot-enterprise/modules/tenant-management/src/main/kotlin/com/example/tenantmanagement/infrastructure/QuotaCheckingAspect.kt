package com.example.tenantmanagement.infrastructure

import com.example.tenantmanagement.application.QuotaEnforcementService
import com.example.tenantmanagement.domain.QuotaExceededException
import com.example.tenantmanagement.domain.QuotaType
import com.example.shared.tenant.TenantContext
import org.aspectj.lang.ProceedingJoinPoint
import org.aspectj.lang.annotation.Around
import org.aspectj.lang.annotation.Aspect
import org.springframework.stereotype.Component
import java.util.*

/**
 * Annotation to mark methods that should be quota-checked
 */
@Target(AnnotationTarget.FUNCTION, AnnotationTarget.CLASS)
@Retention(AnnotationRetention.RUNTIME)
annotation class CheckQuota(
    val type: QuotaType
)

/**
 * Aspect for automatic quota enforcement
 * 
 * Usage:
 * @CheckQuota(type = QuotaType.API_CALLS_PER_HOUR)
 * @GetMapping("/api/data")
 * fun getData(): ResponseEntity<Data> { ... }
 */
@Aspect
@Component
class QuotaCheckingAspect(
    private val quotaEnforcementService: QuotaEnforcementService
) {
    
    /**
     * Intercept methods annotated with @CheckQuota
     */
    @Around("@annotation(checkQuota)")
    fun enforceQuota(joinPoint: ProceedingJoinPoint, checkQuota: CheckQuota): Any? {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: throw IllegalStateException("Tenant context not set")
        
        // Check quota before executing method
        try {
            quotaEnforcementService.enforceQuota(tenantId, checkQuota.type)
        } catch (e: QuotaExceededException) {
            // Log and re-throw
            throw e
        }
        
        // Execute the method
        return joinPoint.proceed()
    }
}

/**
 * Annotation for rate limiting (requests per time period)
 */
@Target(AnnotationTarget.FUNCTION, AnnotationTarget.CLASS)
@Retention(AnnotationRetention.RUNTIME)
annotation class RateLimit

/**
 * Aspect for rate limiting
 */
@Aspect
@Component
class RateLimitingAspect(
    private val quotaEnforcementService: QuotaEnforcementService
) {
    
    /**
     * Intercept methods annotated with @RateLimit
     */
    @Around("@annotation(rateLimit)")
    fun enforceRateLimit(joinPoint: ProceedingJoinPoint, rateLimit: RateLimit): Any? {
        val tenantId = TenantContext.getCurrentTenantId()
            ?: throw IllegalStateException("Tenant context not set")
        
        // Check rate limit using token bucket
        if (!quotaEnforcementService.allowRequest(tenantId)) {
            throw RuntimeException("Rate limit exceeded for tenant $tenantId")
        }
        
        // Execute the method
        return joinPoint.proceed()
    }
}
