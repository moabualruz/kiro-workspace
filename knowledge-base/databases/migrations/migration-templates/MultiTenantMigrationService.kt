package com.example.service

import org.flywaydb.core.Flyway
import org.springframework.jdbc.core.JdbcTemplate
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional
import java.time.LocalDateTime
import java.util.*
import javax.sql.DataSource

/**
 * Multi-Tenant Migration Service Template
 * 
 * This service handles database migrations for multi-tenant applications
 * with schema-per-tenant architecture.
 */
@Service
class MultiTenantMigrationService(
    private val dataSource: DataSource,
    private val jdbcTemplate: JdbcTemplate,
    private val tenantRepository: TenantRepository,
    private val migrationLogRepository: MigrationLogRepository
) {
    
    /**
     * Migrate all tenants to latest version
     */
    @Transactional
    fun migrateAllTenants() {
        val tenants = tenantRepository.findAll()
        
        for (tenant in tenants) {
            try {
                migrateTenant(tenant.id)
            } catch (e: Exception) {
                logMigrationError(tenant.id, e)
                throw e
            }
        }
    }
    
    /**
     * Migrate specific tenant
     */
    @Transactional
    fun migrateTenant(tenantId: String) {
        val tenant = tenantRepository.findById(tenantId)
            ?: throw TenantNotFoundException(tenantId)
        
        val schemaName = getSchemaName(tenantId)
        
        // Log migration start
        val migrationLog = MigrationLog(
            tenantId = tenantId,
            status = "STARTED",
            startedAt = LocalDateTime.now()
        )
        migrationLogRepository.save(migrationLog)
        
        try {
            // Create schema if not exists
            createSchemaIfNotExists(schemaName)
            
            // Run Flyway migration
            val flyway = Flyway.configure()
                .dataSource(dataSource)
                .schemas(schemaName)
                .locations("classpath:db/migration")
                .baselineOnMigrate(true)
                .load()
            
            flyway.migrate()
            
            // Update migration log
            migrationLog.status = "COMPLETED"
            migrationLog.completedAt = LocalDateTime.now()
            migrationLogRepository.save(migrationLog)
            
        } catch (e: Exception) {
            // Update migration log with error
            migrationLog.status = "FAILED"
            migrationLog.errorMessage = e.message
            migrationLog.completedAt = LocalDateTime.now()
            migrationLogRepository.save(migrationLog)
            
            throw MigrationException("Failed to migrate tenant $tenantId", e)
        }
    }
    
    /**
     * Migrate tenants in waves (gradual rollout)
     */
    @Transactional
    fun migrateInWaves(waveSize: Int = 10) {
        val tenants = tenantRepository.findAll()
        val waves = tenants.chunked(waveSize)
        
        for ((waveIndex, wave) in waves.withIndex()) {
            println("Starting wave ${waveIndex + 1} with ${wave.size} tenants")
            
            for (tenant in wave) {
                migrateTenant(tenant.id)
            }
            
            // Wait between waves
            if (waveIndex < waves.size - 1) {
                println("Waiting 5 minutes before next wave...")
                Thread.sleep(5 * 60 * 1000)
            }
        }
    }
    
    /**
     * Rollback tenant to previous version
     */
    @Transactional
    fun rollbackTenant(tenantId: String) {
        val schemaName = getSchemaName(tenantId)
        
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .schemas(schemaName)
            .locations("classpath:db/rollback")
            .load()
        
        // Note: Flyway Community doesn't support rollback
        // Use Liquibase or manual rollback scripts
        throw UnsupportedOperationException(
            "Rollback not supported in Flyway Community. Use Liquibase or manual scripts."
        )
    }
    
    /**
     * Get migration status for tenant
     */
    fun getMigrationStatus(tenantId: String): MigrationStatus {
        val schemaName = getSchemaName(tenantId)
        
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .schemas(schemaName)
            .locations("classpath:db/migration")
            .load()
        
        val info = flyway.info()
        
        return MigrationStatus(
            tenantId = tenantId,
            currentVersion = info.current()?.version?.toString() ?: "NONE",
            pendingMigrations = info.pending().size,
            appliedMigrations = info.applied().size,
            migrations = info.all.map { migration ->
                MigrationInfo(
                    version = migration.version.toString(),
                    description = migration.description,
                    type = migration.type.name,
                    installedOn = migration.installedOn,
                    executionTime = migration.executionTime,
                    success = migration.success
                )
            }
        )
    }
    
    /**
     * Validate migration for tenant
     */
    fun validateMigration(tenantId: String): Boolean {
        val schemaName = getSchemaName(tenantId)
        
        return try {
            val flyway = Flyway.configure()
                .dataSource(dataSource)
                .schemas(schemaName)
                .locations("classpath:db/migration")
                .load()
            
            flyway.validate()
            true
        } catch (e: Exception) {
            false
        }
    }
    
    /**
     * Create schema if not exists
     */
    private fun createSchemaIfNotExists(schemaName: String) {
        jdbcTemplate.execute("CREATE SCHEMA IF NOT EXISTS $schemaName")
    }
    
    /**
     * Get schema name for tenant
     */
    private fun getSchemaName(tenantId: String): String {
        return "tenant_${tenantId.replace("-", "_")}"
    }
    
    /**
     * Log migration error
     */
    private fun logMigrationError(tenantId: String, error: Exception) {
        val migrationLog = MigrationLog(
            tenantId = tenantId,
            status = "FAILED",
            errorMessage = error.message,
            startedAt = LocalDateTime.now(),
            completedAt = LocalDateTime.now()
        )
        migrationLogRepository.save(migrationLog)
    }
}

/**
 * Tenant Repository
 */
interface TenantRepository {
    fun findAll(): List<Tenant>
    fun findById(id: String): Tenant?
}

/**
 * Migration Log Repository
 */
interface MigrationLogRepository {
    fun save(log: MigrationLog): MigrationLog
    fun findByTenantId(tenantId: String): List<MigrationLog>
}

/**
 * Tenant Entity
 */
data class Tenant(
    val id: String,
    val name: String,
    val createdAt: LocalDateTime = LocalDateTime.now()
)

/**
 * Migration Log Entity
 */
data class MigrationLog(
    val id: UUID = UUID.randomUUID(),
    val tenantId: String,
    var status: String,
    var startedAt: LocalDateTime,
    var completedAt: LocalDateTime? = null,
    var errorMessage: String? = null
)

/**
 * Migration Status DTO
 */
data class MigrationStatus(
    val tenantId: String,
    val currentVersion: String,
    val pendingMigrations: Int,
    val appliedMigrations: Int,
    val migrations: List<MigrationInfo>
)

/**
 * Migration Info DTO
 */
data class MigrationInfo(
    val version: String,
    val description: String,
    val type: String,
    val installedOn: LocalDateTime?,
    val executionTime: Int,
    val success: Boolean
)

/**
 * Custom Exceptions
 */
class TenantNotFoundException(tenantId: String) : 
    RuntimeException("Tenant not found: $tenantId")

class MigrationException(message: String, cause: Throwable? = null) : 
    RuntimeException(message, cause)
