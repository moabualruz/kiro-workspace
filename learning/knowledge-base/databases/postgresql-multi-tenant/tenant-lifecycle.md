# Tenant Lifecycle Management

## Overview

Tenant lifecycle management encompasses the complete journey of a tenant from initial provisioning through active operation to eventual deprovisioning. Proper lifecycle management ensures data integrity, security, and operational efficiency throughout the tenant's existence.

## Lifecycle Stages

```
Provisioning → Active → Suspended → Archived → Deprovisioned
```

### Stage Definitions

- **Provisioning**: Initial setup of tenant resources (schema, data, configuration)
- **Active**: Normal operational state with full access
- **Suspended**: Temporarily disabled (e.g., payment issues, policy violations)
- **Archived**: Long-term storage with read-only access
- **Deprovisioned**: Complete removal of tenant data and resources

## Tenant Provisioning

### 1. Tenant Registration

```kotlin
// TenantProvisioningService.kt
@Service
class TenantProvisioningService(
    private val tenantRepository: TenantRepository,
    private val schemaProvisioningService: SchemaProvisioningService,
    private val configurationService: ConfigurationService,
    private val eventPublisher: ApplicationEventPublisher
) {
    
    @Transactional
    fun provisionTenant(request: TenantProvisioningRequest): Tenant {
        // 1. Validate request
        validateProvisioningRequest(request)
        
        // 2. Create tenant record
        val tenant = Tenant(
            id = UUID.randomUUID(),
            name = request.name,
            slug = generateSlug(request.name),
            plan = request.plan,
            status = TenantStatus.PROVISIONING,
            createdAt = Instant.now()
        )
        
        val savedTenant = tenantRepository.save(tenant)
        
        try {
            // 3. Provision database schema
            schemaProvisioningService.provisionSchema(savedTenant.id)
            
            // 4. Initialize configuration
            configurationService.initializeDefaults(savedTenant.id)
            
            // 5. Create default admin user
            createDefaultAdmin(savedTenant, request.adminEmail)
            
            // 6. Set up initial data
            seedInitialData(savedTenant.id)
            
            // 7. Update status to active
            savedTenant.status = TenantStatus.ACTIVE
            tenantRepository.save(savedTenant)
            
            // 8. Publish provisioning event
            eventPublisher.publishEvent(
                TenantProvisionedEvent(savedTenant.id, savedTenant.name)
            )
            
            return savedTenant
            
        } catch (e: Exception) {
            // Rollback on failure
            handleProvisioningFailure(savedTenant, e)
            throw TenantProvisioningException(
                "Failed to provision tenant: ${e.message}",
                e
            )
        }
    }
    
    private fun validateProvisioningRequest(request: TenantProvisioningRequest) {
        // Check for duplicate slug
        if (tenantRepository.existsBySlug(request.slug)) {
            throw DuplicateTenantException("Tenant slug already exists")
        }
        
        // Validate email format
        if (!isValidEmail(request.adminEmail)) {
            throw InvalidEmailException("Invalid admin email format")
        }
        
        // Check plan limits
        if (!canProvisionNewTenant(request.plan)) {
            throw QuotaExceededException("Tenant provisioning quota exceeded")
        }
    }
    
    private fun handleProvisioningFailure(tenant: Tenant, error: Exception) {
        // Mark tenant as failed
        tenant.status = TenantStatus.PROVISIONING_FAILED
        tenant.errorMessage = error.message
        tenantRepository.save(tenant)
        
        // Attempt cleanup
        try {
            schemaProvisioningService.cleanupFailedProvisioning(tenant.id)
        } catch (cleanupError: Exception) {
            logger.error("Failed to cleanup after provisioning failure", cleanupError)
        }
    }
}
```

### 2. Schema Provisioning (Schema-Per-Tenant)

```kotlin
// SchemaProvisioningService.kt
@Service
class SchemaProvisioningService(
    private val jdbcTemplate: JdbcTemplate,
    private val flywayConfig: FlywayConfiguration
) {
    
    fun provisionSchema(tenantId: UUID) {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        // 1. Create schema
        jdbcTemplate.execute("CREATE SCHEMA IF NOT EXISTS $schemaName")
        
        // 2. Run Flyway migrations
        val flyway = Flyway.configure()
            .dataSource(flywayConfig.dataSource)
            .schemas(schemaName)
            .locations("classpath:db/migration/tenant")
            .table("flyway_schema_history")
            .load()
        
        val result = flyway.migrate()
        
        logger.info(
            "Provisioned schema for tenant {}: {} migrations applied",
            tenantId,
            result.migrationsExecuted
        )
        
        // 3. Grant permissions
        grantSchemaPermissions(schemaName)
        
        // 4. Set default privileges
        setDefaultPrivileges(schemaName)
    }
    
    private fun grantSchemaPermissions(schemaName: String) {
        jdbcTemplate.execute("""
            GRANT USAGE ON SCHEMA $schemaName TO app_user;
            GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA $schemaName TO app_user;
            GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA $schemaName TO app_user;
            GRANT ALL PRIVILEGES ON ALL FUNCTIONS IN SCHEMA $schemaName TO app_user;
        """.trimIndent())
    }
    
    private fun setDefaultPrivileges(schemaName: String) {
        jdbcTemplate.execute("""
            ALTER DEFAULT PRIVILEGES IN SCHEMA $schemaName
            GRANT ALL ON TABLES TO app_user;
            
            ALTER DEFAULT PRIVILEGES IN SCHEMA $schemaName
            GRANT ALL ON SEQUENCES TO app_user;
            
            ALTER DEFAULT PRIVILEGES IN SCHEMA $schemaName
            GRANT EXECUTE ON FUNCTIONS TO app_user;
        """.trimIndent())
    }
    
    fun cleanupFailedProvisioning(tenantId: UUID) {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        try {
            jdbcTemplate.execute("DROP SCHEMA IF EXISTS $schemaName CASCADE")
            logger.info("Cleaned up failed provisioning for tenant {}", tenantId)
        } catch (e: Exception) {
            logger.error("Failed to cleanup schema for tenant {}", tenantId, e)
            throw e
        }
    }
}
```

### 3. Initial Data Seeding

```kotlin
// TenantDataSeeder.kt
@Service
class TenantDataSeeder(
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun seedInitialData(tenantId: UUID) {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        // Set search path
        jdbcTemplate.execute("SET search_path TO $schemaName")
        
        try {
            // Seed default roles
            seedDefaultRoles()
            
            // Seed default settings
            seedDefaultSettings()
            
            // Seed sample data (if requested)
            if (shouldSeedSampleData(tenantId)) {
                seedSampleData()
            }
            
        } finally {
            // Reset search path
            jdbcTemplate.execute("SET search_path TO public")
        }
    }
    
    private fun seedDefaultRoles() {
        jdbcTemplate.execute("""
            INSERT INTO roles (id, name, permissions) VALUES
            (uuid_generate_v4(), 'admin', ARRAY['*']),
            (uuid_generate_v4(), 'user', ARRAY['read', 'write']),
            (uuid_generate_v4(), 'viewer', ARRAY['read'])
        """.trimIndent())
    }
    
    private fun seedDefaultSettings() {
        jdbcTemplate.execute("""
            INSERT INTO settings (key, value) VALUES
            ('timezone', 'UTC'),
            ('date_format', 'YYYY-MM-DD'),
            ('language', 'en')
        """.trimIndent())
    }
}
```

## Tenant Suspension

### Suspend Tenant

```kotlin
// TenantSuspensionService.kt
@Service
class TenantSuspensionService(
    private val tenantRepository: TenantRepository,
    private val eventPublisher: ApplicationEventPublisher
) {
    
    @Transactional
    fun suspendTenant(tenantId: UUID, reason: String) {
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { TenantNotFoundException("Tenant not found: $tenantId") }
        
        require(tenant.status == TenantStatus.ACTIVE) {
            "Can only suspend active tenants"
        }
        
        // Update status
        tenant.status = TenantStatus.SUSPENDED
        tenant.suspendedAt = Instant.now()
        tenant.suspensionReason = reason
        tenantRepository.save(tenant)
        
        // Publish event
        eventPublisher.publishEvent(
            TenantSuspendedEvent(tenantId, reason)
        )
        
        logger.warn("Tenant {} suspended: {}", tenantId, reason)
    }
    
    @Transactional
    fun reactivateTenant(tenantId: UUID) {
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { TenantNotFoundException("Tenant not found: $tenantId") }
        
        require(tenant.status == TenantStatus.SUSPENDED) {
            "Can only reactivate suspended tenants"
        }
        
        // Update status
        tenant.status = TenantStatus.ACTIVE
        tenant.suspendedAt = null
        tenant.suspensionReason = null
        tenantRepository.save(tenant)
        
        // Publish event
        eventPublisher.publishEvent(
            TenantReactivatedEvent(tenantId)
        )
        
        logger.info("Tenant {} reactivated", tenantId)
    }
}
```

### Suspension Interceptor

```kotlin
// TenantStatusInterceptor.kt
@Component
class TenantStatusInterceptor(
    private val tenantRepository: TenantRepository
) : HandlerInterceptor {
    
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        val tenantId = TenantContext.getTenantId()
        
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { TenantNotFoundException("Tenant not found") }
        
        when (tenant.status) {
            TenantStatus.SUSPENDED -> {
                throw TenantSuspendedException(
                    "Tenant is suspended: ${tenant.suspensionReason}"
                )
            }
            TenantStatus.ARCHIVED -> {
                throw TenantArchivedException("Tenant is archived")
            }
            TenantStatus.DEPROVISIONED -> {
                throw TenantDeprovisionedException("Tenant has been deprovisioned")
            }
            TenantStatus.ACTIVE -> return true
            else -> throw IllegalStateException("Invalid tenant status: ${tenant.status}")
        }
    }
}
```

## Tenant Archival

### Archive Tenant

```kotlin
// TenantArchivalService.kt
@Service
class TenantArchivalService(
    private val tenantRepository: TenantRepository,
    private val backupService: TenantBackupService,
    private val storageService: ArchiveStorageService,
    private val eventPublisher: ApplicationEventPublisher
) {
    
    @Transactional
    fun archiveTenant(tenantId: UUID): ArchiveResult {
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { TenantNotFoundException("Tenant not found: $tenantId") }
        
        require(tenant.status == TenantStatus.SUSPENDED) {
            "Tenant must be suspended before archival"
        }
        
        try {
            // 1. Create full backup
            val backup = backupService.createFullBackup(tenantId)
            
            // 2. Upload to archive storage (e.g., S3 Glacier)
            val archiveLocation = storageService.uploadToArchive(
                tenantId,
                backup
            )
            
            // 3. Update tenant status
            tenant.status = TenantStatus.ARCHIVED
            tenant.archivedAt = Instant.now()
            tenant.archiveLocation = archiveLocation
            tenantRepository.save(tenant)
            
            // 4. Optionally remove from active database
            if (shouldRemoveFromActiveDb(tenant)) {
                removeFromActiveDatabase(tenantId)
            }
            
            // 5. Publish event
            eventPublisher.publishEvent(
                TenantArchivedEvent(tenantId, archiveLocation)
            )
            
            return ArchiveResult(
                tenantId = tenantId,
                archiveLocation = archiveLocation,
                backupSize = backup.size,
                archivedAt = Instant.now()
            )
            
        } catch (e: Exception) {
            logger.error("Failed to archive tenant {}", tenantId, e)
            throw TenantArchivalException("Archival failed: ${e.message}", e)
        }
    }
    
    @Transactional
    fun restoreFromArchive(tenantId: UUID): Tenant {
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { TenantNotFoundException("Tenant not found: $tenantId") }
        
        require(tenant.status == TenantStatus.ARCHIVED) {
            "Can only restore archived tenants"
        }
        
        try {
            // 1. Download from archive storage
            val backup = storageService.downloadFromArchive(
                tenant.archiveLocation!!
            )
            
            // 2. Restore database
            backupService.restoreBackup(tenantId, backup)
            
            // 3. Update status
            tenant.status = TenantStatus.SUSPENDED // Restore to suspended, not active
            tenant.archivedAt = null
            tenant.archiveLocation = null
            tenantRepository.save(tenant)
            
            // 4. Publish event
            eventPublisher.publishEvent(
                TenantRestoredEvent(tenantId)
            )
            
            return tenant
            
        } catch (e: Exception) {
            logger.error("Failed to restore tenant {}", tenantId, e)
            throw TenantRestoreException("Restore failed: ${e.message}", e)
        }
    }
}
```

## Tenant Deprovisioning

### Deprovision Tenant

```kotlin
// TenantDeprovisioningService.kt
@Service
class TenantDeprovisioningService(
    private val tenantRepository: TenantRepository,
    private val backupService: TenantBackupService,
    private val schemaProvisioningService: SchemaProvisioningService,
    private val auditService: AuditService,
    private val eventPublisher: ApplicationEventPublisher
) {
    
    @Transactional
    fun deprovisionTenant(
        tenantId: UUID,
        createFinalBackup: Boolean = true
    ): DeprovisioningResult {
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { TenantNotFoundException("Tenant not found: $tenantId") }
        
        require(tenant.status == TenantStatus.ARCHIVED) {
            "Tenant must be archived before deprovisioning"
        }
        
        try {
            val result = DeprovisioningResult(tenantId = tenantId)
            
            // 1. Create final backup (if requested)
            if (createFinalBackup) {
                result.finalBackupLocation = backupService.createFinalBackup(tenantId)
            }
            
            // 2. Audit log the deprovisioning
            auditService.logDeprovisioning(tenantId, tenant.name)
            
            // 3. Drop schema
            schemaProvisioningService.dropSchema(tenantId)
            
            // 4. Mark tenant as deprovisioned (keep record for audit)
            tenant.status = TenantStatus.DEPROVISIONED
            tenant.deprovisionedAt = Instant.now()
            tenantRepository.save(tenant)
            
            // 5. Publish event
            eventPublisher.publishEvent(
                TenantDeprovisionedEvent(tenantId, tenant.name)
            )
            
            logger.info("Tenant {} deprovisioned successfully", tenantId)
            return result
            
        } catch (e: Exception) {
            logger.error("Failed to deprovision tenant {}", tenantId, e)
            throw TenantDeprovisioningException(
                "Deprovisioning failed: ${e.message}",
                e
            )
        }
    }
    
    fun scheduleDeprovisioning(tenantId: UUID, scheduledDate: Instant) {
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { TenantNotFoundException("Tenant not found: $tenantId") }
        
        tenant.scheduledDeprovisioningDate = scheduledDate
        tenantRepository.save(tenant)
        
        logger.info(
            "Tenant {} scheduled for deprovisioning on {}",
            tenantId,
            scheduledDate
        )
    }
}
```

### Schema Cleanup

```kotlin
// Extension to SchemaProvisioningService
fun SchemaProvisioningService.dropSchema(tenantId: UUID) {
    val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
    
    try {
        // Drop schema and all objects
        jdbcTemplate.execute("DROP SCHEMA IF EXISTS $schemaName CASCADE")
        
        logger.info("Dropped schema for tenant {}", tenantId)
        
    } catch (e: Exception) {
        logger.error("Failed to drop schema for tenant {}", tenantId, e)
        throw SchemaDropException("Failed to drop schema: ${e.message}", e)
    }
}
```

## Tenant Status Model

```kotlin
// Tenant.kt
@Entity
@Table(name = "tenants")
data class Tenant(
    @Id
    val id: UUID = UUID.randomUUID(),
    
    @Column(nullable = false)
    var name: String,
    
    @Column(nullable = false, unique = true)
    val slug: String,
    
    @Enumerated(EnumType.STRING)
    @Column(nullable = false)
    var status: TenantStatus,
    
    @Column(name = "created_at", nullable = false)
    val createdAt: Instant,
    
    @Column(name = "suspended_at")
    var suspendedAt: Instant? = null,
    
    @Column(name = "suspension_reason")
    var suspensionReason: String? = null,
    
    @Column(name = "archived_at")
    var archivedAt: Instant? = null,
    
    @Column(name = "archive_location")
    var archiveLocation: String? = null,
    
    @Column(name = "deprovisioned_at")
    var deprovisionedAt: Instant? = null,
    
    @Column(name = "scheduled_deprovisioning_date")
    var scheduledDeprovisioningDate: Instant? = null,
    
    @Column(name = "error_message")
    var errorMessage: String? = null
)

enum class TenantStatus {
    PROVISIONING,
    PROVISIONING_FAILED,
    ACTIVE,
    SUSPENDED,
    ARCHIVED,
    DEPROVISIONED
}
```

## Lifecycle Events

```kotlin
// Tenant lifecycle events
sealed class TenantLifecycleEvent(open val tenantId: UUID)

data class TenantProvisionedEvent(
    override val tenantId: UUID,
    val tenantName: String
) : TenantLifecycleEvent(tenantId)

data class TenantSuspendedEvent(
    override val tenantId: UUID,
    val reason: String
) : TenantLifecycleEvent(tenantId)

data class TenantReactivatedEvent(
    override val tenantId: UUID
) : TenantLifecycleEvent(tenantId)

data class TenantArchivedEvent(
    override val tenantId: UUID,
    val archiveLocation: String
) : TenantLifecycleEvent(tenantId)

data class TenantRestoredEvent(
    override val tenantId: UUID
) : TenantLifecycleEvent(tenantId)

data class TenantDeprovisionedEvent(
    override val tenantId: UUID,
    val tenantName: String
) : TenantLifecycleEvent(tenantId)
```

## Automated Lifecycle Management

### Scheduled Deprovisioning Job

```kotlin
// ScheduledDeprovisioningJob.kt
@Component
class ScheduledDeprovisioningJob(
    private val tenantRepository: TenantRepository,
    private val deprovisioningService: TenantDeprovisioningService
) {
    
    @Scheduled(cron = "0 0 2 * * *") // Run daily at 2 AM
    fun processScheduledDeprovisionings() {
        val now = Instant.now()
        
        val tenantsToDeprovision = tenantRepository
            .findByStatusAndScheduledDeprovisioningDateBefore(
                TenantStatus.ARCHIVED,
                now
            )
        
        tenantsToDeprovision.forEach { tenant ->
            try {
                logger.info("Processing scheduled deprovisioning for tenant {}", tenant.id)
                deprovisioningService.deprovisionTenant(tenant.id)
            } catch (e: Exception) {
                logger.error(
                    "Failed to deprovision tenant {} on schedule",
                    tenant.id,
                    e
                )
            }
        }
    }
}
```

## Best Practices

### 1. Always Create Backups

Before any destructive operation (suspension, archival, deprovisioning), create a backup:

```kotlin
fun safeSuspend(tenantId: UUID) {
    // Create backup before suspension
    backupService.createBackup(tenantId)
    
    // Then suspend
    suspensionService.suspendTenant(tenantId, "Payment overdue")
}
```

### 2. Implement Grace Periods

Give tenants time to resolve issues before archival:

```kotlin
val SUSPENSION_GRACE_PERIOD = Duration.ofDays(30)
val ARCHIVAL_GRACE_PERIOD = Duration.ofDays(90)

fun checkForArchival(tenant: Tenant) {
    if (tenant.status == TenantStatus.SUSPENDED) {
        val suspendedDuration = Duration.between(
            tenant.suspendedAt,
            Instant.now()
        )
        
        if (suspendedDuration > ARCHIVAL_GRACE_PERIOD) {
            archivalService.archiveTenant(tenant.id)
        }
    }
}
```

### 3. Audit All Lifecycle Changes

```kotlin
@Aspect
@Component
class TenantLifecycleAuditAspect(
    private val auditService: AuditService
) {
    
    @AfterReturning("execution(* com.example.service.Tenant*Service.*(..))")
    fun auditLifecycleChange(joinPoint: JoinPoint) {
        val method = joinPoint.signature.name
        val args = joinPoint.args
        
        auditService.log(
            action = method,
            tenantId = extractTenantId(args),
            timestamp = Instant.now(),
            details = args.toString()
        )
    }
}
```

### 4. Notify Stakeholders

Send notifications for lifecycle changes:

```kotlin
@EventListener
fun handleTenantSuspended(event: TenantSuspendedEvent) {
    // Notify tenant admins
    notificationService.notifyTenantAdmins(
        event.tenantId,
        "Your account has been suspended: ${event.reason}"
    )
    
    // Notify internal team
    notificationService.notifyOpsTeam(
        "Tenant ${event.tenantId} suspended: ${event.reason}"
    )
}
```

## References

- [PostgreSQL Schema Management](https://www.postgresql.org/docs/16/ddl-schemas.html)
- [Spring Boot Transaction Management](https://docs.spring.io/spring-framework/docs/current/reference/html/data-access.html#transaction)
- [Flyway Database Migrations](https://flywaydb.org/documentation/)
