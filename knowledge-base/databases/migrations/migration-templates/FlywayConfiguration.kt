package com.example.config

import org.flywaydb.core.Flyway
import org.springframework.boot.autoconfigure.flyway.FlywayProperties
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration
import org.springframework.core.env.Environment
import javax.sql.DataSource

/**
 * Flyway Configuration Template
 * 
 * This template provides a basic Flyway configuration for Spring Boot applications.
 * Customize based on your specific needs.
 */
@Configuration
class FlywayConfiguration(
    private val environment: Environment
) {
    
    /**
     * Basic Flyway bean configuration
     */
    @Bean
    fun flyway(dataSource: DataSource): Flyway {
        return Flyway.configure()
            .dataSource(dataSource)
            .locations("classpath:db/migration")
            .baselineOnMigrate(true)
            .load()
    }
}

/**
 * Multi-Tenant Flyway Configuration Template
 * 
 * This template provides Flyway configuration for multi-tenant applications
 * where each tenant has a separate schema.
 */
@Configuration
class MultiTenantFlywayConfiguration(
    private val tenantService: TenantService
) {
    
    /**
     * Migrate all tenant schemas
     */
    @Bean
    fun multiTenantFlyway(dataSource: DataSource): FlywayMigrator {
        return FlywayMigrator(dataSource, tenantService)
    }
}

/**
 * Flyway migrator for multi-tenant environments
 */
class FlywayMigrator(
    private val dataSource: DataSource,
    private val tenantService: TenantService
) {
    
    /**
     * Migrate all tenants to latest version
     */
    fun migrateAllTenants() {
        val tenants = tenantService.getAllTenants()
        
        for (tenant in tenants) {
            migrateTenant(tenant.id)
        }
    }
    
    /**
     * Migrate specific tenant
     */
    fun migrateTenant(tenantId: String) {
        val schemaName = getSchemaName(tenantId)
        
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .schemas(schemaName)
            .locations("classpath:db/migration")
            .baselineOnMigrate(true)
            .load()
        
        flyway.migrate()
    }
    
    /**
     * Get schema name for tenant
     */
    private fun getSchemaName(tenantId: String): String {
        return "tenant_${tenantId.replace("-", "_")}"
    }
}

/**
 * Tenant service interface
 */
interface TenantService {
    fun getAllTenants(): List<Tenant>
}

/**
 * Tenant data class
 */
data class Tenant(
    val id: String,
    val name: String
)

/**
 * Advanced Flyway Configuration with Custom Callbacks
 */
@Configuration
class AdvancedFlywayConfiguration {
    
    @Bean
    fun flyway(dataSource: DataSource): Flyway {
        return Flyway.configure()
            .dataSource(dataSource)
            .locations("classpath:db/migration")
            .baselineOnMigrate(true)
            .callbacks(MigrationCallback())
            .load()
    }
}

/**
 * Custom migration callback for logging and monitoring
 */
class MigrationCallback : org.flywaydb.core.api.callback.Callback {
    
    override fun supports(event: org.flywaydb.core.api.callback.Event?): Boolean {
        return true
    }
    
    override fun canHandleInTransaction(event: org.flywaydb.core.api.callback.Event?): Boolean {
        return true
    }
    
    override fun handle(event: org.flywaydb.core.api.callback.Event?, context: org.flywaydb.core.api.callback.Context?) {
        when (event) {
            org.flywaydb.core.api.callback.Event.BEFORE_MIGRATE -> {
                println("Starting migration...")
            }
            org.flywaydb.core.api.callback.Event.AFTER_MIGRATE -> {
                println("Migration completed successfully")
            }
            org.flywaydb.core.api.callback.Event.AFTER_MIGRATE_ERROR -> {
                println("Migration failed!")
            }
            else -> {}
        }
    }
}

/**
 * Conditional Flyway Configuration based on Environment
 */
@Configuration
class ConditionalFlywayConfiguration(
    private val environment: Environment
) {
    
    @Bean
    fun flyway(dataSource: DataSource): Flyway {
        val isProduction = environment.activeProfiles.contains("prod")
        
        return Flyway.configure()
            .dataSource(dataSource)
            .locations("classpath:db/migration")
            .baselineOnMigrate(!isProduction)  // Only baseline in non-prod
            .outOfOrder(false)  // Strict ordering in production
            .load()
    }
}
