# Schema Versioning Per Tenant

## Overview

In multi-tenant systems with schema-per-tenant architecture, managing schema versions across multiple tenant schemas is complex. Each tenant may have different schema versions, and migrations must be coordinated carefully to maintain consistency while allowing for gradual rollouts and tenant-specific customizations.

## Versioning Strategies

### Unified Versioning

All tenants run the same schema version:

**Advantages**:

- Simple to manage
- Consistent behavior across tenants
- Easier debugging and support

**Disadvantages**:

- Cannot customize per tenant
- Must coordinate all tenant migrations
- Risky for large deployments

**Implementation**:

```kotlin
// UnifiedVersioningService.kt
@Service
class UnifiedVersioningService(
    private val flywayMigrator: FlywayMigrator,
    private val tenantService: TenantService
) {
    
    fun migrateAllTenantsToVersion(version: String) {
        val tenants = tenantService.getAllTenants()
        
        for (tenant in tenants) {
            flywayMigrator.migrateTenant(tenant.id, version)
            logger.info("Migrated tenant ${tenant.id} to version $version")
        }
    }
}
```

### Gradual Rollout

Migrate tenants in waves to reduce risk:

**Advantages**:

- Reduces risk of widespread issues
- Allows monitoring between waves
- Can rollback individual waves

**Disadvantages**:

- More complex to manage
- Temporary schema inconsistency
- Requires careful coordination

**Implementation**:

```kotlin
// GradualRolloutService.kt
@Service
class GradualRolloutService(
    private val flywayMigrator: FlywayMigrator,
    private val tenantService: TenantService,
    private val healthCheckService: HealthCheckService
) {
    
    fun migrateInWaves(version: String, waveSize: Int = 10) {
        val tenants = tenantService.getAllTenants()
        val waves = tenants.chunked(waveSize)
        
        for ((waveIndex, wave) in waves.withIndex()) {
            logger.info("Starting wave ${waveIndex + 1} with ${wave.size} tenants")
            
            for (tenant in wave) {
                try {
                    flywayMigrator.migrateTenant(tenant.id, version)
                    
                    // Verify migration
                    if (!healthCheckService.isTenantHealthy(tenant.id)) {
                        throw MigrationException("Health check failed for tenant ${tenant.id}")
                    }
                    
                    logger.info("Successfully migrated tenant ${tenant.id}")
                } catch (e: Exception) {
                    logger.error("Migration failed for tenant ${tenant.id}", e)
                    // Rollback this tenant
                    flywayMigrator.rollbackTenant(tenant.id)
                    throw e
                }
            }
            
            // Wait between waves
            if (waveIndex < waves.size - 1) {
                logger.info("Waiting 5 minutes before next wave...")
                Thread.sleep(5 * 60 * 1000)
            }
        }
    }
}
```

### Tenant-Specific Versioning

Different tenants can run different schema versions:

**Advantages**:

- Maximum flexibility
- Can customize per tenant
- Allows A/B testing

**Disadvantages**:

- Complex to manage
- Difficult to debug
- High maintenance burden

**Implementation**:

```kotlin
// TenantSpecificVersioningService.kt
@Service
class TenantSpecificVersioningService(
    private val flywayMigrator: FlywayMigrator,
    private val tenantRepository: TenantRepository
) {
    
    fun migrateTenantToVersion(tenantId: String, version: String) {
        val tenant = tenantRepository.findById(tenantId)
            ?: throw TenantNotFoundException(tenantId)
        
        // Check if tenant is allowed to use this version
        if (!isTenantEligibleForVersion(tenant, version)) {
            throw MigrationException("Tenant ${tenant.id} not eligible for version $version")
        }
        
        flywayMigrator.migrateTenant(tenantId, version)
        
        // Update tenant schema version
        tenant.schemaVersion = version
        tenantRepository.save(tenant)
        
        logger.info("Tenant ${tenant.id} migrated to version $version")
    }
    
    private fun isTenantEligibleForVersion(tenant: Tenant, version: String): Boolean {
        // Check tenant plan, features, etc.
        return when (tenant.plan) {
            "free" -> version in listOf("v1", "v2")
            "pro" -> version in listOf("v1", "v2", "v3")
            "enterprise" -> true
            else -> false
        }
    }
}
```

## Version Tracking

### Schema Version Table

Track schema version for each tenant:

```sql
-- V1__create_schema_versions_table.sql
CREATE TABLE schema_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id VARCHAR(255) NOT NULL UNIQUE,
    current_version VARCHAR(50) NOT NULL,
    previous_version VARCHAR(50),
    migrated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    migration_status VARCHAR(20) NOT NULL DEFAULT 'completed',
    migration_error TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_schema_versions_tenant_id ON schema_versions(tenant_id);
CREATE INDEX idx_schema_versions_current_version ON schema_versions(current_version);
```

### Version Tracking Service

```kotlin
// SchemaVersionTrackingService.kt
@Service
class SchemaVersionTrackingService(
    private val schemaVersionRepository: SchemaVersionRepository,
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun recordMigration(tenantId: String, newVersion: String) {
        val currentVersion = getCurrentVersion(tenantId)
        
        val schemaVersion = SchemaVersion(
            tenantId = tenantId,
            currentVersion = newVersion,
            previousVersion = currentVersion,
            migrationStatus = "completed",
            migratedAt = LocalDateTime.now()
        )
        
        schemaVersionRepository.save(schemaVersion)
        logger.info("Recorded migration for tenant $tenantId: $currentVersion -> $newVersion")
    }
    
    fun recordMigrationError(tenantId: String, error: String) {
        val schemaVersion = schemaVersionRepository.findByTenantId(tenantId)
            ?: throw SchemaVersionNotFoundException(tenantId)
        
        schemaVersion.migrationStatus = "failed"
        schemaVersion.migrationError = error
        schemaVersionRepository.save(schemaVersion)
        
        logger.error("Recorded migration error for tenant $tenantId: $error")
    }
    
    fun getCurrentVersion(tenantId: String): String? {
        return schemaVersionRepository.findByTenantId(tenantId)?.currentVersion
    }
    
    fun getVersionHistory(tenantId: String): List<SchemaVersion> {
        return schemaVersionRepository.findByTenantIdOrderByMigratedAtDesc(tenantId)
    }
}

@Entity
@Table(name = "schema_versions")
data class SchemaVersion(
    @Id
    val id: UUID = UUID.randomUUID(),
    
    @Column(name = "tenant_id", nullable = false, unique = true)
    val tenantId: String,
    
    @Column(name = "current_version", nullable = false)
    var currentVersion: String,
    
    @Column(name = "previous_version")
    var previousVersion: String? = null,
    
    @Column(name = "migrated_at", nullable = false)
    var migratedAt: LocalDateTime = LocalDateTime.now(),
    
    @Column(name = "migration_status", nullable = false)
    var migrationStatus: String = "completed",
    
    @Column(name = "migration_error")
    var migrationError: String? = null,
    
    @Column(name = "created_at", nullable = false)
    val createdAt: LocalDateTime = LocalDateTime.now(),
    
    @Column(name = "updated_at", nullable = false)
    var updatedAt: LocalDateTime = LocalDateTime.now()
)
```

## Compatibility Management

### Forward Compatibility

Ensure new code works with old schemas:

```kotlin
// ForwardCompatibleUserRepository.kt
@Repository
class ForwardCompatibleUserRepository(
    private val jdbcTemplate: JdbcTemplate,
    private val schemaVersionService: SchemaVersionTrackingService
) {
    
    fun findUserById(tenantId: String, userId: String): User? {
        val version = schemaVersionService.getCurrentVersion(tenantId)
        
        return when {
            version?.startsWith("v1") == true -> findUserV1(tenantId, userId)
            version?.startsWith("v2") == true -> findUserV2(tenantId, userId)
            version?.startsWith("v3") == true -> findUserV3(tenantId, userId)
            else -> throw UnsupportedSchemaVersionException(version)
        }
    }
    
    private fun findUserV1(tenantId: String, userId: String): User? {
        // Query for v1 schema
        val sql = """
            SELECT id, email, name FROM users WHERE id = ?
        """
        return jdbcTemplate.queryForObject(sql, arrayOf(userId)) { rs, _ ->
            User(
                id = rs.getString("id"),
                email = rs.getString("email"),
                name = rs.getString("name"),
                status = "active"  // Default for v1
            )
        }
    }
    
    private fun findUserV2(tenantId: String, userId: String): User? {
        // Query for v2 schema (added status column)
        val sql = """
            SELECT id, email, name, status FROM users WHERE id = ?
        """
        return jdbcTemplate.queryForObject(sql, arrayOf(userId)) { rs, _ ->
            User(
                id = rs.getString("id"),
                email = rs.getString("email"),
                name = rs.getString("name"),
                status = rs.getString("status")
            )
        }
    }
    
    private fun findUserV3(tenantId: String, userId: String): User? {
        // Query for v3 schema (added metadata column)
        val sql = """
            SELECT id, email, name, status, metadata FROM users WHERE id = ?
        """
        return jdbcTemplate.queryForObject(sql, arrayOf(userId)) { rs, _ ->
            User(
                id = rs.getString("id"),
                email = rs.getString("email"),
                name = rs.getString("name"),
                status = rs.getString("status"),
                metadata = rs.getString("metadata")
            )
        }
    }
}

data class User(
    val id: String,
    val email: String,
    val name: String,
    val status: String,
    val metadata: String? = null
)
```

### Backward Compatibility

Ensure old code works with new schemas:

```kotlin
// BackwardCompatibleUserService.kt
@Service
class BackwardCompatibleUserService(
    private val userRepository: UserRepository,
    private val schemaVersionService: SchemaVersionTrackingService
) {
    
    fun createUser(tenantId: String, request: CreateUserRequest): User {
        val version = schemaVersionService.getCurrentVersion(tenantId)
        
        return when {
            version?.startsWith("v1") == true -> createUserV1(tenantId, request)
            version?.startsWith("v2") == true -> createUserV2(tenantId, request)
            version?.startsWith("v3") == true -> createUserV3(tenantId, request)
            else -> throw UnsupportedSchemaVersionException(version)
        }
    }
    
    private fun createUserV1(tenantId: String, request: CreateUserRequest): User {
        // Create user with v1 schema (no status)
        return userRepository.save(
            User(
                id = UUID.randomUUID().toString(),
                email = request.email,
                name = request.name,
                status = "active"
            )
        )
    }
    
    private fun createUserV2(tenantId: String, request: CreateUserRequest): User {
        // Create user with v2 schema (with status)
        return userRepository.save(
            User(
                id = UUID.randomUUID().toString(),
                email = request.email,
                name = request.name,
                status = request.status ?: "active"
            )
        )
    }
    
    private fun createUserV3(tenantId: String, request: CreateUserRequest): User {
        // Create user with v3 schema (with metadata)
        return userRepository.save(
            User(
                id = UUID.randomUUID().toString(),
                email = request.email,
                name = request.name,
                status = request.status ?: "active",
                metadata = request.metadata
            )
        )
    }
}

data class CreateUserRequest(
    val email: String,
    val name: String,
    val status: String? = null,
    val metadata: String? = null
)
```

## Version Compatibility Matrix

### Tracking Compatibility

```kotlin
// VersionCompatibilityService.kt
@Service
class VersionCompatibilityService {
    
    private val compatibilityMatrix = mapOf(
        "v1" to listOf("v1", "v2", "v3"),  // v1 can upgrade to v2 or v3
        "v2" to listOf("v2", "v3"),        // v2 can upgrade to v3
        "v3" to listOf("v3")               // v3 is latest
    )
    
    fun canUpgrade(currentVersion: String, targetVersion: String): Boolean {
        val compatibleVersions = compatibilityMatrix[currentVersion] ?: return false
        return targetVersion in compatibleVersions
    }
    
    fun getUpgradePath(currentVersion: String, targetVersion: String): List<String> {
        if (!canUpgrade(currentVersion, targetVersion)) {
            throw IncompatibleVersionException(currentVersion, targetVersion)
        }
        
        // Return intermediate versions if needed
        return when {
            currentVersion == targetVersion -> listOf(currentVersion)
            currentVersion == "v1" && targetVersion == "v3" -> listOf("v1", "v2", "v3")
            else -> listOf(currentVersion, targetVersion)
        }
    }
}
```

## Monitoring and Reporting

### Version Distribution Report

```kotlin
// VersionDistributionService.kt
@Service
class VersionDistributionService(
    private val schemaVersionRepository: SchemaVersionRepository
) {
    
    fun getVersionDistribution(): Map<String, Int> {
        val allVersions = schemaVersionRepository.findAll()
        return allVersions
            .groupingBy { it.currentVersion }
            .eachCount()
    }
    
    fun getTenantsOnVersion(version: String): List<String> {
        return schemaVersionRepository.findByCurrentVersion(version)
            .map { it.tenantId }
    }
    
    fun generateVersionReport(): String {
        val distribution = getVersionDistribution()
        val total = distribution.values.sum()
        
        return buildString {
            appendLine("Schema Version Distribution Report")
            appendLine("==================================")
            appendLine()
            
            for ((version, count) in distribution.toSortedMap()) {
                val percentage = (count.toDouble() / total) * 100
                appendLine("$version: $count tenants (${"%.1f".format(percentage)}%)")
            }
            
            appendLine()
            appendLine("Total Tenants: $total")
        }
    }
}
```

### Migration Status Dashboard

```kotlin
// MigrationStatusController.kt
@RestController
@RequestMapping("/api/admin/migrations")
class MigrationStatusController(
    private val schemaVersionService: SchemaVersionTrackingService,
    private val versionDistributionService: VersionDistributionService
) {
    
    @GetMapping("/status")
    fun getMigrationStatus(): MigrationStatusResponse {
        val distribution = versionDistributionService.getVersionDistribution()
        
        return MigrationStatusResponse(
            versionDistribution = distribution,
            totalTenants = distribution.values.sum(),
            latestVersion = distribution.keys.maxOrNull() ?: "unknown"
        )
    }
    
    @GetMapping("/tenant/{tenantId}/history")
    fun getTenantMigrationHistory(@PathVariable tenantId: String): List<MigrationHistoryItem> {
        return schemaVersionService.getVersionHistory(tenantId)
            .map { version ->
                MigrationHistoryItem(
                    version = version.currentVersion,
                    previousVersion = version.previousVersion,
                    migratedAt = version.migratedAt,
                    status = version.migrationStatus,
                    error = version.migrationError
                )
            }
    }
}

data class MigrationStatusResponse(
    val versionDistribution: Map<String, Int>,
    val totalTenants: Int,
    val latestVersion: String
)

data class MigrationHistoryItem(
    val version: String,
    val previousVersion: String?,
    val migratedAt: LocalDateTime,
    val status: String,
    val error: String?
)
```

## Best Practices Summary

1. **Start with Unified Versioning**: Begin with all tenants on same version
2. **Plan Gradual Rollout**: Use waves to reduce risk
3. **Track Versions**: Maintain schema version table for each tenant
4. **Test Compatibility**: Test forward and backward compatibility
5. **Monitor Distribution**: Track which tenants are on which versions
6. **Document Changes**: Document version-specific behavior
7. **Automate Rollout**: Automate migration process with health checks
8. **Communicate**: Notify tenants of upcoming migrations
9. **Rollback Plan**: Always have rollback strategy per tenant
10. **Audit Trail**: Maintain complete audit trail of migrations

## References

- [Multi-Tenant Database Patterns](https://www.bytebase.com/blog/multi-tenant-database-architecture-patterns-explained/)
- [Schema Versioning Strategies](https://martinfowler.com/articles/patterns-of-distributed-systems/version-vector.html)
- [Flyway Multi-Tenant](https://flywaydb.org/documentation/command/migrate)
