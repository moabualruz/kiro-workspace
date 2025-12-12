package {{project_name}}.infrastructure.audit

import kotlinx.coroutines.*
import java.time.Instant
import java.util.UUID
import java.security.MessageDigest

/**
 * HIPAA-compliant audit logger for tracking PHI access and security events.
 * Implements §164.312(b) Audit Controls requirement.
 */
interface AuditLogger {
    suspend fun logPhiAccess(entry: PhiAccessEntry): AuditLogEntry
    suspend fun logAuthentication(entry: AuthenticationEntry): AuditLogEntry
    suspend fun logSystemEvent(entry: SystemEventEntry): AuditLogEntry
    suspend fun queryByUser(userId: String, startDate: Instant, endDate: Instant): List<AuditLogEntry>
    suspend fun queryByPatient(patientId: String, startDate: Instant, endDate: Instant): List<AuditLogEntry>
    suspend fun queryFailedAttempts(since: Instant): List<AuditLogEntry>
    suspend fun verifyIntegrity(): IntegrityCheckResult
}

/**
 * Audit log entry with all required HIPAA fields.
 */
data class AuditLogEntry(
    val id: UUID = UUID.randomUUID(),
    val timestamp: Instant = Instant.now(),
    val userId: String,
    val userRole: String,
    val patientId: String? = null,
    val action: AuditAction,
    val resourceType: String? = null,
    val resourceId: String? = null,
    val ipAddress: String,
    val userAgent: String? = null,
    val location: String? = null,
    val result: AuditResult,
    val errorCode: String? = null,
    val phiFields: List<String> = emptyList(),
    val description: String? = null,
    val previousHash: String? = null,
    val entryHash: String
) {
    companion object {
        fun calculateHash(entry: AuditLogEntry): String {
            val data = "${entry.id}|${entry.timestamp}|${entry.userId}|${entry.action}|" +
                    "${entry.resourceType}|${entry.resourceId}|${entry.result}|${entry.previousHash}"
            return MessageDigest.getInstance("SHA-256")
                .digest(data.toByteArray())
                .joinToString("") { "%02x".format(it) }
        }
    }
}

enum class AuditAction {
    VIEW, CREATE, UPDATE, DELETE, EXPORT,
    LOGIN, LOGOUT, LOGIN_FAILED, PASSWORD_CHANGE,
    CONFIG_CHANGE, PERMISSION_CHANGE, ROLE_ASSIGNMENT,
    BACKUP, RESTORE, KEY_ROTATION
}

enum class AuditResult {
    SUCCESS, FAILURE
}

/**
 * PHI access entry for logging patient data access.
 */
data class PhiAccessEntry(
    val userId: String,
    val userRole: String,
    val patientId: String,
    val action: AuditAction,
    val resourceType: String,
    val resourceId: String,
    val phiFields: List<String>,
    val ipAddress: String,
    val userAgent: String? = null,
    val result: AuditResult = AuditResult.SUCCESS,
    val errorCode: String? = null
)

/**
 * Authentication event entry.
 */
data class AuthenticationEntry(
    val userId: String,
    val action: AuditAction,
    val authMethod: String,
    val ipAddress: String,
    val userAgent: String? = null,
    val result: AuditResult,
    val errorCode: String? = null
)

/**
 * System event entry for configuration and security changes.
 */
data class SystemEventEntry(
    val userId: String,
    val userRole: String,
    val action: AuditAction,
    val resourceType: String,
    val description: String,
    val ipAddress: String,
    val result: AuditResult = AuditResult.SUCCESS,
    val errorCode: String? = null
)

/**
 * Result of integrity verification check.
 */
data class IntegrityCheckResult(
    val isValid: Boolean,
    val totalEntries: Long,
    val checkedEntries: Long,
    val invalidEntries: List<UUID> = emptyList(),
    val message: String
)

/**
 * Repository interface for audit log persistence.
 */
interface AuditLogRepository {
    suspend fun save(entry: AuditLogEntry): AuditLogEntry
    suspend fun findByUser(userId: String, startDate: Instant, endDate: Instant): List<AuditLogEntry>
    suspend fun findByPatient(patientId: String, startDate: Instant, endDate: Instant): List<AuditLogEntry>
    suspend fun findFailedAttempts(since: Instant): List<AuditLogEntry>
    suspend fun findLastEntry(): AuditLogEntry?
    suspend fun findAll(limit: Int = 1000): List<AuditLogEntry>
    suspend fun count(): Long
}

/**
 * Default implementation of HIPAA audit logger with tamper-proof hash chain.
 */
class HipaaAuditLogger(
    private val repository: AuditLogRepository,
    private val scope: CoroutineScope = CoroutineScope(Dispatchers.IO)
) : AuditLogger {

    override suspend fun logPhiAccess(entry: PhiAccessEntry): AuditLogEntry {
        return createAndSaveEntry(
            userId = entry.userId,
            userRole = entry.userRole,
            patientId = entry.patientId,
            action = entry.action,
            resourceType = entry.resourceType,
            resourceId = entry.resourceId,
            ipAddress = entry.ipAddress,
            userAgent = entry.userAgent,
            result = entry.result,
            errorCode = entry.errorCode,
            phiFields = entry.phiFields
        )
    }

    override suspend fun logAuthentication(entry: AuthenticationEntry): AuditLogEntry {
        return createAndSaveEntry(
            userId = entry.userId,
            userRole = "AUTHENTICATING",
            action = entry.action,
            resourceType = "Authentication",
            description = "Auth method: ${entry.authMethod}",
            ipAddress = entry.ipAddress,
            userAgent = entry.userAgent,
            result = entry.result,
            errorCode = entry.errorCode
        )
    }

    override suspend fun logSystemEvent(entry: SystemEventEntry): AuditLogEntry {
        return createAndSaveEntry(
            userId = entry.userId,
            userRole = entry.userRole,
            action = entry.action,
            resourceType = entry.resourceType,
            description = entry.description,
            ipAddress = entry.ipAddress,
            result = entry.result,
            errorCode = entry.errorCode
        )
    }

    override suspend fun queryByUser(
        userId: String,
        startDate: Instant,
        endDate: Instant
    ): List<AuditLogEntry> {
        return repository.findByUser(userId, startDate, endDate)
    }

    override suspend fun queryByPatient(
        patientId: String,
        startDate: Instant,
        endDate: Instant
    ): List<AuditLogEntry> {
        return repository.findByPatient(patientId, startDate, endDate)
    }

    override suspend fun queryFailedAttempts(since: Instant): List<AuditLogEntry> {
        return repository.findFailedAttempts(since)
    }

    override suspend fun verifyIntegrity(): IntegrityCheckResult {
        val entries = repository.findAll()
        val totalEntries = repository.count()
        val invalidEntries = mutableListOf<UUID>()

        for (i in 1 until entries.size) {
            val current = entries[i]
            val previous = entries[i - 1]

            // Verify hash chain
            if (current.previousHash != previous.entryHash) {
                invalidEntries.add(current.id)
            }

            // Verify entry hash
            val calculatedHash = AuditLogEntry.calculateHash(current)
            if (current.entryHash != calculatedHash) {
                invalidEntries.add(current.id)
            }
        }

        return IntegrityCheckResult(
            isValid = invalidEntries.isEmpty(),
            totalEntries = totalEntries,
            checkedEntries = entries.size.toLong(),
            invalidEntries = invalidEntries,
            message = if (invalidEntries.isEmpty()) {
                "All audit log entries verified successfully"
            } else {
                "Found ${invalidEntries.size} tampered entries"
            }
        )
    }

    private suspend fun createAndSaveEntry(
        userId: String,
        userRole: String,
        patientId: String? = null,
        action: AuditAction,
        resourceType: String? = null,
        resourceId: String? = null,
        ipAddress: String,
        userAgent: String? = null,
        location: String? = null,
        result: AuditResult,
        errorCode: String? = null,
        phiFields: List<String> = emptyList(),
        description: String? = null
    ): AuditLogEntry {
        // Get previous entry for hash chain
        val previousEntry = repository.findLastEntry()

        // Create entry with hash
        val entry = AuditLogEntry(
            userId = userId,
            userRole = userRole,
            patientId = patientId,
            action = action,
            resourceType = resourceType,
            resourceId = resourceId,
            ipAddress = ipAddress,
            userAgent = userAgent,
            location = location,
            result = result,
            errorCode = errorCode,
            phiFields = phiFields,
            description = description,
            previousHash = previousEntry?.entryHash,
            entryHash = "" // Temporary, will be calculated
        )

        // Calculate and set hash
        val entryWithHash = entry.copy(entryHash = AuditLogEntry.calculateHash(entry))

        // Save asynchronously
        return scope.async {
            repository.save(entryWithHash)
        }.await()
    }
}

/**
 * Example JPA entity for audit log persistence.
 */
/*
@Entity
@Table(name = "audit_logs")
data class AuditLogEntity(
    @Id
    val id: UUID = UUID.randomUUID(),
    
    @Column(nullable = false)
    val timestamp: Instant = Instant.now(),
    
    @Column(nullable = false)
    val userId: String,
    
    @Column(nullable = false)
    val userRole: String,
    
    @Column
    val patientId: String? = null,
    
    @Enumerated(EnumType.STRING)
    @Column(nullable = false)
    val action: AuditAction,
    
    @Column
    val resourceType: String? = null,
    
    @Column
    val resourceId: String? = null,
    
    @Column(nullable = false)
    val ipAddress: String,
    
    @Column
    val userAgent: String? = null,
    
    @Column
    val location: String? = null,
    
    @Enumerated(EnumType.STRING)
    @Column(nullable = false)
    val result: AuditResult,
    
    @Column
    val errorCode: String? = null,
    
    @Column(columnDefinition = "TEXT")
    val phiFields: String? = null, // JSON array
    
    @Column(columnDefinition = "TEXT")
    val description: String? = null,
    
    @Column
    val previousHash: String? = null,
    
    @Column(nullable = false)
    val entryHash: String
)
*/
