package com.example.shared.tenant

/**
 * Tenant context holder using ThreadLocal for multi-tenant support.
 * Stores tenant ID and metadata for the current request/operation.
 */
object TenantContext {
    private val tenantId: ThreadLocal<String> = ThreadLocal()
    private val tenantMetadata: ThreadLocal<Map<String, Any>> = ThreadLocal()

    fun setTenantId(id: String) {
        tenantId.set(id)
    }

    fun getTenantId(): String? {
        return tenantId.get()
    }

    fun setMetadata(metadata: Map<String, Any>) {
        tenantMetadata.set(metadata)
    }

    fun getMetadata(): Map<String, Any>? {
        return tenantMetadata.get()
    }

    fun clear() {
        tenantId.remove()
        tenantMetadata.remove()
    }

    /**
     * Execute a block of code with a specific tenant context.
     */
    fun <T> withTenant(tenantId: String, metadata: Map<String, Any> = emptyMap(), block: () -> T): T {
        try {
            setTenantId(tenantId)
            setMetadata(metadata)
            return block()
        } finally {
            clear()
        }
    }
}
