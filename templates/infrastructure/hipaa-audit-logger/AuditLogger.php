<?php

namespace {{ProjectName}}\Infrastructure\Audit;

use DateTime;
use DateTimeImmutable;
use Ramsey\Uuid\Uuid;
use Ramsey\Uuid\UuidInterface;

/**
 * HIPAA-compliant audit logger for tracking PHI access and security events.
 * Implements §164.312(b) Audit Controls requirement.
 */
interface AuditLogger
{
    public function logPhiAccess(PhiAccessEntry $entry): AuditLogEntry;
    public function logAuthentication(AuthenticationEntry $entry): AuditLogEntry;
    public function logSystemEvent(SystemEventEntry $entry): AuditLogEntry;
    public function queryByUser(string $userId, DateTime $startDate, DateTime $endDate): array;
    public function queryByPatient(string $patientId, DateTime $startDate, DateTime $endDate): array;
    public function queryFailedAttempts(DateTime $since): array;
    public function verifyIntegrity(): IntegrityCheckResult;
}

/**
 * Audit log entry with all required HIPAA fields.
 */
class AuditLogEntry
{
    public function __construct(
        public readonly UuidInterface $id,
        public readonly DateTimeImmutable $timestamp,
        public readonly string $userId,
        public readonly string $userRole,
        public readonly ?string $patientId,
        public readonly AuditAction $action,
        public readonly ?string $resourceType,
        public readonly ?string $resourceId,
        public readonly string $ipAddress,
        public readonly ?string $userAgent,
        public readonly ?string $location,
        public readonly AuditResult $result,
        public readonly ?string $errorCode,
        public readonly array $phiFields,
        public readonly ?string $description,
        public readonly ?string $previousHash,
        public readonly string $entryHash
    ) {}

    public static function calculateHash(AuditLogEntry $entry): string
    {
        $data = sprintf(
            '%s|%s|%s|%s|%s|%s|%s|%s',
            $entry->id->toString(),
            $entry->timestamp->format('c'),
            $entry->userId,
            $entry->action->value,
            $entry->resourceType ?? '',
            $entry->resourceId ?? '',
            $entry->result->value,
            $entry->previousHash ?? ''
        );

        return hash('sha256', $data);
    }
}

enum AuditAction: string
{
    case VIEW = 'VIEW';
    case CREATE = 'CREATE';
    case UPDATE = 'UPDATE';
    case DELETE = 'DELETE';
    case EXPORT = 'EXPORT';
    case LOGIN = 'LOGIN';
    case LOGOUT = 'LOGOUT';
    case LOGIN_FAILED = 'LOGIN_FAILED';
    case PASSWORD_CHANGE = 'PASSWORD_CHANGE';
    case CONFIG_CHANGE = 'CONFIG_CHANGE';
    case PERMISSION_CHANGE = 'PERMISSION_CHANGE';
    case ROLE_ASSIGNMENT = 'ROLE_ASSIGNMENT';
    case BACKUP = 'BACKUP';
    case RESTORE = 'RESTORE';
    case KEY_ROTATION = 'KEY_ROTATION';
}

enum AuditResult: string
{
    case SUCCESS = 'SUCCESS';
    case FAILURE = 'FAILURE';
}

/**
 * PHI access entry for logging patient data access.
 */
class PhiAccessEntry
{
    public function __construct(
        public readonly string $userId,
        public readonly string $userRole,
        public readonly string $patientId,
        public readonly AuditAction $action,
        public readonly string $resourceType,
        public readonly string $resourceId,
        public readonly array $phiFields,
        public readonly string $ipAddress,
        public readonly ?string $userAgent = null,
        public readonly AuditResult $result = AuditResult::SUCCESS,
        public readonly ?string $errorCode = null
    ) {}
}

/**
 * Authentication event entry.
 */
class AuthenticationEntry
{
    public function __construct(
        public readonly string $userId,
        public readonly AuditAction $action,
        public readonly string $authMethod,
        public readonly string $ipAddress,
        public readonly ?string $userAgent = null,
        public readonly AuditResult $result = AuditResult::SUCCESS,
        public readonly ?string $errorCode = null
    ) {}
}

/**
 * System event entry for configuration and security changes.
 */
class SystemEventEntry
{
    public function __construct(
        public readonly string $userId,
        public readonly string $userRole,
        public readonly AuditAction $action,
        public readonly string $resourceType,
        public readonly string $description,
        public readonly string $ipAddress,
        public readonly AuditResult $result = AuditResult::SUCCESS,
        public readonly ?string $errorCode = null
    ) {}
}

/**
 * Result of integrity verification check.
 */
class IntegrityCheckResult
{
    public function __construct(
        public readonly bool $isValid,
        public readonly int $totalEntries,
        public readonly int $checkedEntries,
        public readonly array $invalidEntries,
        public readonly string $message
    ) {}
}

/**
 * Repository interface for audit log persistence.
 */
interface AuditLogRepository
{
    public function save(AuditLogEntry $entry): AuditLogEntry;
    public function findByUser(string $userId, DateTime $startDate, DateTime $endDate): array;
    public function findByPatient(string $patientId, DateTime $startDate, DateTime $endDate): array;
    public function findFailedAttempts(DateTime $since): array;
    public function findLastEntry(): ?AuditLogEntry;
    public function findAll(int $limit = 1000): array;
    public function count(): int;
}

/**
 * Default implementation of HIPAA audit logger with tamper-proof hash chain.
 */
class HipaaAuditLogger implements AuditLogger
{
    public function __construct(
        private readonly AuditLogRepository $repository
    ) {}

    public function logPhiAccess(PhiAccessEntry $entry): AuditLogEntry
    {
        return $this->createAndSaveEntry(
            userId: $entry->userId,
            userRole: $entry->userRole,
            patientId: $entry->patientId,
            action: $entry->action,
            resourceType: $entry->resourceType,
            resourceId: $entry->resourceId,
            ipAddress: $entry->ipAddress,
            userAgent: $entry->userAgent,
            result: $entry->result,
            errorCode: $entry->errorCode,
            phiFields: $entry->phiFields
        );
    }

    public function logAuthentication(AuthenticationEntry $entry): AuditLogEntry
    {
        return $this->createAndSaveEntry(
            userId: $entry->userId,
            userRole: 'AUTHENTICATING',
            action: $entry->action,
            resourceType: 'Authentication',
            description: "Auth method: {$entry->authMethod}",
            ipAddress: $entry->ipAddress,
            userAgent: $entry->userAgent,
            result: $entry->result,
            errorCode: $entry->errorCode
        );
    }

    public function logSystemEvent(SystemEventEntry $entry): AuditLogEntry
    {
        return $this->createAndSaveEntry(
            userId: $entry->userId,
            userRole: $entry->userRole,
            action: $entry->action,
            resourceType: $entry->resourceType,
            description: $entry->description,
            ipAddress: $entry->ipAddress,
            result: $entry->result,
            errorCode: $entry->errorCode
        );
    }

    public function queryByUser(string $userId, DateTime $startDate, DateTime $endDate): array
    {
        return $this->repository->findByUser($userId, $startDate, $endDate);
    }

    public function queryByPatient(string $patientId, DateTime $startDate, DateTime $endDate): array
    {
        return $this->repository->findByPatient($patientId, $startDate, $endDate);
    }

    public function queryFailedAttempts(DateTime $since): array
    {
        return $this->repository->findFailedAttempts($since);
    }

    public function verifyIntegrity(): IntegrityCheckResult
    {
        $entries = $this->repository->findAll();
        $totalEntries = $this->repository->count();
        $invalidEntries = [];

        for ($i = 1; $i < count($entries); $i++) {
            $current = $entries[$i];
            $previous = $entries[$i - 1];

            // Verify hash chain
            if ($current->previousHash !== $previous->entryHash) {
                $invalidEntries[] = $current->id->toString();
            }

            // Verify entry hash
            $calculatedHash = AuditLogEntry::calculateHash($current);
            if ($current->entryHash !== $calculatedHash) {
                $invalidEntries[] = $current->id->toString();
            }
        }

        return new IntegrityCheckResult(
            isValid: empty($invalidEntries),
            totalEntries: $totalEntries,
            checkedEntries: count($entries),
            invalidEntries: $invalidEntries,
            message: empty($invalidEntries)
                ? 'All audit log entries verified successfully'
                : sprintf('Found %d tampered entries', count($invalidEntries))
        );
    }

    private function createAndSaveEntry(
        string $userId,
        string $userRole,
        ?string $patientId = null,
        AuditAction $action,
        ?string $resourceType = null,
        ?string $resourceId = null,
        string $ipAddress,
        ?string $userAgent = null,
        ?string $location = null,
        AuditResult $result,
        ?string $errorCode = null,
        array $phiFields = [],
        ?string $description = null
    ): AuditLogEntry {
        // Get previous entry for hash chain
        $previousEntry = $this->repository->findLastEntry();

        // Create entry with temporary hash
        $entry = new AuditLogEntry(
            id: Uuid::uuid4(),
            timestamp: new DateTimeImmutable(),
            userId: $userId,
            userRole: $userRole,
            patientId: $patientId,
            action: $action,
            resourceType: $resourceType,
            resourceId: $resourceId,
            ipAddress: $ipAddress,
            userAgent: $userAgent,
            location: $location,
            result: $result,
            errorCode: $errorCode,
            phiFields: $phiFields,
            description: $description,
            previousHash: $previousEntry?->entryHash,
            entryHash: '' // Temporary
        );

        // Calculate and create final entry with hash
        $entryHash = AuditLogEntry::calculateHash($entry);
        $finalEntry = new AuditLogEntry(
            id: $entry->id,
            timestamp: $entry->timestamp,
            userId: $entry->userId,
            userRole: $entry->userRole,
            patientId: $entry->patientId,
            action: $entry->action,
            resourceType: $entry->resourceType,
            resourceId: $entry->resourceId,
            ipAddress: $entry->ipAddress,
            userAgent: $entry->userAgent,
            location: $entry->location,
            result: $entry->result,
            errorCode: $entry->errorCode,
            phiFields: $entry->phiFields,
            description: $entry->description,
            previousHash: $entry->previousHash,
            entryHash: $entryHash
        );

        return $this->repository->save($finalEntry);
    }
}

/**
 * Example Doctrine entity for audit log persistence.
 */
/*
use Doctrine\ORM\Mapping as ORM;

#[ORM\Entity]
#[ORM\Table(name: 'audit_logs')]
class AuditLogEntity
{
    #[ORM\Id]
    #[ORM\Column(type: 'uuid')]
    private UuidInterface $id;

    #[ORM\Column(type: 'datetime_immutable')]
    private DateTimeImmutable $timestamp;

    #[ORM\Column(type: 'string')]
    private string $userId;

    #[ORM\Column(type: 'string')]
    private string $userRole;

    #[ORM\Column(type: 'string', nullable: true)]
    private ?string $patientId;

    #[ORM\Column(type: 'string', enumType: AuditAction::class)]
    private AuditAction $action;

    #[ORM\Column(type: 'string', nullable: true)]
    private ?string $resourceType;

    #[ORM\Column(type: 'string', nullable: true)]
    private ?string $resourceId;

    #[ORM\Column(type: 'string')]
    private string $ipAddress;

    #[ORM\Column(type: 'string', nullable: true)]
    private ?string $userAgent;

    #[ORM\Column(type: 'string', nullable: true)]
    private ?string $location;

    #[ORM\Column(type: 'string', enumType: AuditResult::class)]
    private AuditResult $result;

    #[ORM\Column(type: 'string', nullable: true)]
    private ?string $errorCode;

    #[ORM\Column(type: 'json')]
    private array $phiFields;

    #[ORM\Column(type: 'text', nullable: true)]
    private ?string $description;

    #[ORM\Column(type: 'string', nullable: true)]
    private ?string $previousHash;

    #[ORM\Column(type: 'string')]
    private string $entryHash;
}
*/
