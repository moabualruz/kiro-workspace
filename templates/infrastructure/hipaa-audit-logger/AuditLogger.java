package {{project_name}}.infrastructure.audit;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.time.Instant;
import java.util.List;
import java.util.Optional;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;

/**
 * HIPAA-compliant audit logger for tracking PHI access and security events.
 * Implements §164.312(b) Audit Controls requirement.
 */
public interface AuditLogger {
    CompletableFuture<AuditLogEntry> logPhiAccess(PhiAccessEntry entry);
    CompletableFuture<AuditLogEntry> logAuthentication(AuthenticationEntry entry);
    CompletableFuture<AuditLogEntry> logSystemEvent(SystemEventEntry entry);
    CompletableFuture<List<AuditLogEntry>> queryByUser(String userId, Instant startDate, Instant endDate);
    CompletableFuture<List<AuditLogEntry>> queryByPatient(String patientId, Instant startDate, Instant endDate);
    CompletableFuture<List<AuditLogEntry>> queryFailedAttempts(Instant since);
    CompletableFuture<IntegrityCheckResult> verifyIntegrity();
}

/**
 * Audit log entry with all required HIPAA fields.
 */
public class AuditLogEntry {
    private final UUID id;
    private final Instant timestamp;
    private final String userId;
    private final String userRole;
    private final String patientId;
    private final AuditAction action;
    private final String resourceType;
    private final String resourceId;
    private final String ipAddress;
    private final String userAgent;
    private final String location;
    private final AuditResult result;
    private final String errorCode;
    private final List<String> phiFields;
    private final String description;
    private final String previousHash;
    private final String entryHash;

    public AuditLogEntry(
            UUID id,
            Instant timestamp,
            String userId,
            String userRole,
            String patientId,
            AuditAction action,
            String resourceType,
            String resourceId,
            String ipAddress,
            String userAgent,
            String location,
            AuditResult result,
            String errorCode,
            List<String> phiFields,
            String description,
            String previousHash,
            String entryHash) {
        this.id = id;
        this.timestamp = timestamp;
        this.userId = userId;
        this.userRole = userRole;
        this.patientId = patientId;
        this.action = action;
        this.resourceType = resourceType;
        this.resourceId = resourceId;
        this.ipAddress = ipAddress;
        this.userAgent = userAgent;
        this.location = location;
        this.result = result;
        this.errorCode = errorCode;
        this.phiFields = phiFields;
        this.description = description;
        this.previousHash = previousHash;
        this.entryHash = entryHash;
    }

    public static String calculateHash(AuditLogEntry entry) {
        String data = String.join("|",
                entry.id.toString(),
                entry.timestamp.toString(),
                entry.userId,
                entry.action.name(),
                entry.resourceType != null ? entry.resourceType : "",
                entry.resourceId != null ? entry.resourceId : "",
                entry.result.name(),
                entry.previousHash != null ? entry.previousHash : ""
        );

        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            byte[] hash = digest.digest(data.getBytes(StandardCharsets.UTF_8));
            StringBuilder hexString = new StringBuilder();
            for (byte b : hash) {
                String hex = Integer.toHexString(0xff & b);
                if (hex.length() == 1) hexString.append('0');
                hexString.append(hex);
            }
            return hexString.toString();
        } catch (NoSuchAlgorithmException e) {
            throw new RuntimeException("SHA-256 algorithm not available", e);
        }
    }

    // Getters
    public UUID getId() { return id; }
    public Instant getTimestamp() { return timestamp; }
    public String getUserId() { return userId; }
    public String getUserRole() { return userRole; }
    public String getPatientId() { return patientId; }
    public AuditAction getAction() { return action; }
    public String getResourceType() { return resourceType; }
    public String getResourceId() { return resourceId; }
    public String getIpAddress() { return ipAddress; }
    public String getUserAgent() { return userAgent; }
    public String getLocation() { return location; }
    public AuditResult getResult() { return result; }
    public String getErrorCode() { return errorCode; }
    public List<String> getPhiFields() { return phiFields; }
    public String getDescription() { return description; }
    public String getPreviousHash() { return previousHash; }
    public String getEntryHash() { return entryHash; }
}

public enum AuditAction {
    VIEW, CREATE, UPDATE, DELETE, EXPORT,
    LOGIN, LOGOUT, LOGIN_FAILED, PASSWORD_CHANGE,
    CONFIG_CHANGE, PERMISSION_CHANGE, ROLE_ASSIGNMENT,
    BACKUP, RESTORE, KEY_ROTATION
}

public enum AuditResult {
    SUCCESS, FAILURE
}

/**
 * PHI access entry for logging patient data access.
 */
public class PhiAccessEntry {
    private final String userId;
    private final String userRole;
    private final String patientId;
    private final AuditAction action;
    private final String resourceType;
    private final String resourceId;
    private final List<String> phiFields;
    private final String ipAddress;
    private final String userAgent;
    private final AuditResult result;
    private final String errorCode;

    public PhiAccessEntry(
            String userId,
            String userRole,
            String patientId,
            AuditAction action,
            String resourceType,
            String resourceId,
            List<String> phiFields,
            String ipAddress,
            String userAgent,
            AuditResult result,
            String errorCode) {
        this.userId = userId;
        this.userRole = userRole;
        this.patientId = patientId;
        this.action = action;
        this.resourceType = resourceType;
        this.resourceId = resourceId;
        this.phiFields = phiFields;
        this.ipAddress = ipAddress;
        this.userAgent = userAgent;
        this.result = result != null ? result : AuditResult.SUCCESS;
        this.errorCode = errorCode;
    }

    // Getters
    public String getUserId() { return userId; }
    public String getUserRole() { return userRole; }
    public String getPatientId() { return patientId; }
    public AuditAction getAction() { return action; }
    public String getResourceType() { return resourceType; }
    public String getResourceId() { return resourceId; }
    public List<String> getPhiFields() { return phiFields; }
    public String getIpAddress() { return ipAddress; }
    public String getUserAgent() { return userAgent; }
    public AuditResult getResult() { return result; }
    public String getErrorCode() { return errorCode; }
}

/**
 * Authentication event entry.
 */
public class AuthenticationEntry {
    private final String userId;
    private final AuditAction action;
    private final String authMethod;
    private final String ipAddress;
    private final String userAgent;
    private final AuditResult result;
    private final String errorCode;

    public AuthenticationEntry(
            String userId,
            AuditAction action,
            String authMethod,
            String ipAddress,
            String userAgent,
            AuditResult result,
            String errorCode) {
        this.userId = userId;
        this.action = action;
        this.authMethod = authMethod;
        this.ipAddress = ipAddress;
        this.userAgent = userAgent;
        this.result = result;
        this.errorCode = errorCode;
    }

    // Getters
    public String getUserId() { return userId; }
    public AuditAction getAction() { return action; }
    public String getAuthMethod() { return authMethod; }
    public String getIpAddress() { return ipAddress; }
    public String getUserAgent() { return userAgent; }
    public AuditResult getResult() { return result; }
    public String getErrorCode() { return errorCode; }
}

/**
 * System event entry for configuration and security changes.
 */
public class SystemEventEntry {
    private final String userId;
    private final String userRole;
    private final AuditAction action;
    private final String resourceType;
    private final String description;
    private final String ipAddress;
    private final AuditResult result;
    private final String errorCode;

    public SystemEventEntry(
            String userId,
            String userRole,
            AuditAction action,
            String resourceType,
            String description,
            String ipAddress,
            AuditResult result,
            String errorCode) {
        this.userId = userId;
        this.userRole = userRole;
        this.action = action;
        this.resourceType = resourceType;
        this.description = description;
        this.ipAddress = ipAddress;
        this.result = result != null ? result : AuditResult.SUCCESS;
        this.errorCode = errorCode;
    }

    // Getters
    public String getUserId() { return userId; }
    public String getUserRole() { return userRole; }
    public AuditAction getAction() { return action; }
    public String getResourceType() { return resourceType; }
    public String getDescription() { return description; }
    public String getIpAddress() { return ipAddress; }
    public AuditResult getResult() { return result; }
    public String getErrorCode() { return errorCode; }
}

/**
 * Result of integrity verification check.
 */
public class IntegrityCheckResult {
    private final boolean isValid;
    private final long totalEntries;
    private final long checkedEntries;
    private final List<UUID> invalidEntries;
    private final String message;

    public IntegrityCheckResult(
            boolean isValid,
            long totalEntries,
            long checkedEntries,
            List<UUID> invalidEntries,
            String message) {
        this.isValid = isValid;
        this.totalEntries = totalEntries;
        this.checkedEntries = checkedEntries;
        this.invalidEntries = invalidEntries;
        this.message = message;
    }

    // Getters
    public boolean isValid() { return isValid; }
    public long getTotalEntries() { return totalEntries; }
    public long getCheckedEntries() { return checkedEntries; }
    public List<UUID> getInvalidEntries() { return invalidEntries; }
    public String getMessage() { return message; }
}

/**
 * Repository interface for audit log persistence.
 */
public interface AuditLogRepository {
    CompletableFuture<AuditLogEntry> save(AuditLogEntry entry);
    CompletableFuture<List<AuditLogEntry>> findByUser(String userId, Instant startDate, Instant endDate);
    CompletableFuture<List<AuditLogEntry>> findByPatient(String patientId, Instant startDate, Instant endDate);
    CompletableFuture<List<AuditLogEntry>> findFailedAttempts(Instant since);
    CompletableFuture<Optional<AuditLogEntry>> findLastEntry();
    CompletableFuture<List<AuditLogEntry>> findAll(int limit);
    CompletableFuture<Long> count();
}

/**
 * Default implementation of HIPAA audit logger with tamper-proof hash chain.
 */
public class HipaaAuditLogger implements AuditLogger {
    private final AuditLogRepository repository;

    public HipaaAuditLogger(AuditLogRepository repository) {
        this.repository = repository;
    }

    @Override
    public CompletableFuture<AuditLogEntry> logPhiAccess(PhiAccessEntry entry) {
        return createAndSaveEntry(
                entry.getUserId(),
                entry.getUserRole(),
                entry.getPatientId(),
                entry.getAction(),
                entry.getResourceType(),
                entry.getResourceId(),
                entry.getIpAddress(),
                entry.getUserAgent(),
                null,
                entry.getResult(),
                entry.getErrorCode(),
                entry.getPhiFields(),
                null
        );
    }

    @Override
    public CompletableFuture<AuditLogEntry> logAuthentication(AuthenticationEntry entry) {
        return createAndSaveEntry(
                entry.getUserId(),
                "AUTHENTICATING",
                null,
                entry.getAction(),
                "Authentication",
                null,
                entry.getIpAddress(),
                entry.getUserAgent(),
                null,
                entry.getResult(),
                entry.getErrorCode(),
                List.of(),
                "Auth method: " + entry.getAuthMethod()
        );
    }

    @Override
    public CompletableFuture<AuditLogEntry> logSystemEvent(SystemEventEntry entry) {
        return createAndSaveEntry(
                entry.getUserId(),
                entry.getUserRole(),
                null,
                entry.getAction(),
                entry.getResourceType(),
                null,
                entry.getIpAddress(),
                null,
                null,
                entry.getResult(),
                entry.getErrorCode(),
                List.of(),
                entry.getDescription()
        );
    }

    @Override
    public CompletableFuture<List<AuditLogEntry>> queryByUser(String userId, Instant startDate, Instant endDate) {
        return repository.findByUser(userId, startDate, endDate);
    }

    @Override
    public CompletableFuture<List<AuditLogEntry>> queryByPatient(String patientId, Instant startDate, Instant endDate) {
        return repository.findByPatient(patientId, startDate, endDate);
    }

    @Override
    public CompletableFuture<List<AuditLogEntry>> queryFailedAttempts(Instant since) {
        return repository.findFailedAttempts(since);
    }

    @Override
    public CompletableFuture<IntegrityCheckResult> verifyIntegrity() {
        return repository.findAll(10000).thenCompose(entries ->
                repository.count().thenApply(totalEntries -> {
                    List<UUID> invalidEntries = new java.util.ArrayList<>();

                    for (int i = 1; i < entries.size(); i++) {
                        AuditLogEntry current = entries.get(i);
                        AuditLogEntry previous = entries.get(i - 1);

                        // Verify hash chain
                        if (!previous.getEntryHash().equals(current.getPreviousHash())) {
                            invalidEntries.add(current.getId());
                        }

                        // Verify entry hash
                        String calculatedHash = AuditLogEntry.calculateHash(current);
                        if (!current.getEntryHash().equals(calculatedHash)) {
                            invalidEntries.add(current.getId());
                        }
                    }

                    String message = invalidEntries.isEmpty()
                            ? "All audit log entries verified successfully"
                            : String.format("Found %d tampered entries", invalidEntries.size());

                    return new IntegrityCheckResult(
                            invalidEntries.isEmpty(),
                            totalEntries,
                            entries.size(),
                            invalidEntries,
                            message
                    );
                })
        );
    }

    private CompletableFuture<AuditLogEntry> createAndSaveEntry(
            String userId,
            String userRole,
            String patientId,
            AuditAction action,
            String resourceType,
            String resourceId,
            String ipAddress,
            String userAgent,
            String location,
            AuditResult result,
            String errorCode,
            List<String> phiFields,
            String description) {

        return repository.findLastEntry().thenCompose(previousEntry -> {
            String previousHash = previousEntry.map(AuditLogEntry::getEntryHash).orElse(null);

            AuditLogEntry entry = new AuditLogEntry(
                    UUID.randomUUID(),
                    Instant.now(),
                    userId,
                    userRole,
                    patientId,
                    action,
                    resourceType,
                    resourceId,
                    ipAddress,
                    userAgent,
                    location,
                    result,
                    errorCode,
                    phiFields,
                    description,
                    previousHash,
                    "" // Temporary
            );

            String entryHash = AuditLogEntry.calculateHash(entry);

            AuditLogEntry finalEntry = new AuditLogEntry(
                    entry.getId(),
                    entry.getTimestamp(),
                    entry.getUserId(),
                    entry.getUserRole(),
                    entry.getPatientId(),
                    entry.getAction(),
                    entry.getResourceType(),
                    entry.getResourceId(),
                    entry.getIpAddress(),
                    entry.getUserAgent(),
                    entry.getLocation(),
                    entry.getResult(),
                    entry.getErrorCode(),
                    entry.getPhiFields(),
                    entry.getDescription(),
                    entry.getPreviousHash(),
                    entryHash
            );

            return repository.save(finalEntry);
        });
    }
}

/*
Example JPA Entity:

@Entity
@Table(name = "audit_logs")
public class AuditLogEntity {
    @Id
    private UUID id;

    @Column(nullable = false)
    private Instant timestamp;

    @Column(nullable = false)
    private String userId;

    @Column(nullable = false)
    private String userRole;

    @Column
    private String patientId;

    @Enumerated(EnumType.STRING)
    @Column(nullable = false)
    private AuditAction action;

    @Column
    private String resourceType;

    @Column
    private String resourceId;

    @Column(nullable = false)
    private String ipAddress;

    @Column
    private String userAgent;

    @Column
    private String location;

    @Enumerated(EnumType.STRING)
    @Column(nullable = false)
    private AuditResult result;

    @Column
    private String errorCode;

    @Convert(converter = StringListConverter.class)
    @Column(columnDefinition = "TEXT")
    private List<String> phiFields;

    @Column(columnDefinition = "TEXT")
    private String description;

    @Column
    private String previousHash;

    @Column(nullable = false)
    private String entryHash;
}
*/
