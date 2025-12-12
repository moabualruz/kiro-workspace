package com.example.config

import com.example.shared.tenant.TenantContext
import jakarta.servlet.http.HttpServletRequest
import jakarta.servlet.http.HttpServletResponse
import org.springframework.stereotype.Component
import org.springframework.web.servlet.HandlerInterceptor

/**
 * Interceptor that extracts tenant ID from request headers or JWT claims
 * and sets it in TenantContext for the duration of the request.
 */
@Component
class TenantInterceptor : HandlerInterceptor {
    
    companion object {
        const val TENANT_HEADER = "X-Tenant-ID"
    }

    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        // Extract tenant ID from header
        val tenantId = request.getHeader(TENANT_HEADER)
        
        if (tenantId != null) {
            TenantContext.setTenantId(tenantId)
        } else {
            // In production, you would extract from JWT claims
            // For now, use a default tenant for development
            TenantContext.setTenantId("default-tenant")
        }
        
        return true
    }

    override fun afterCompletion(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        ex: Exception?
    ) {
        TenantContext.clear()
    }
}
