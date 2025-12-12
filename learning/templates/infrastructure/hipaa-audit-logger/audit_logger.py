"""
HIPAA-compliant audit logger for tracking PHI access and security events.
Implements §164.312(b) Audit Controls requirement.
"""

from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from datetime import datetime
from enum import Enum
from hashlib import sha256
from typing import List, Optional
from uuid import UUID, uuid4


class AuditAction(str, Enum):
    """Types of actions that can be audited."""
    VIEW = "VIEW"
    CREATE = "CREATE"
    UPDATE = "UPDATE"
    DELETE = "DELETE"
    EXPORT = "EXPORT"
    LOGIN = "LOGIN"
    LOGOUT = "LOGOUT"
    LOGIN_FAILED = "LOGIN_FAILED"
    PASSWORD_CHANGE = "PASSWORD_CHANGE"
    CONFIG_CHANGE = "CONFIG_CHANGE"
    PERMISSION_CHANGE = "PERMISSION_CHANGE"
    ROLE_ASSIGNMENT = "ROLE_ASSIGNMENT"
    BACKUP = "BACKUP"
    RESTORE = "RESTORE"
    KEY_ROTATION = "KEY_ROTATION"


class AuditResult(str, Enum):
    """Result of an audited action."""
    SUCCESS = "SUCCESS"
    FAILURE = "FAILURE"


@dataclass
class AuditLogEntry:
    """Audit log entry with all required HIPAA fields."""
    id: UUID
    timestamp: datetime
    user_id: str
    user_role: str
    action: AuditAction
    ip_address: str
    result: AuditResult
    entry_hash: str
    patient_id: Optional[str] = None
    resource_type: Optional[str] = None
    resource_id: Optional[str] = None
    user_agent: Optional[str] = None
    location: Optional[str] = None
    error_code: Optional[str] = None
    phi_fields: List[str] = field(default_factory=list)
    description: Optional[str] = None
    previous_hash: Optional[str] = None

    @staticmethod
    def calculate_hash(entry: 'AuditLogEntry') -> str:
        """Calculate SHA-256 hash of the audit log entry."""
        data = '|'.join([
            str(entry.id),
            entry.timestamp.isoformat(),
            entry.user_id,
            entry.action.value,
            entry.resource_type or '',
            entry.resource_id or '',
            entry.result.value,
            entry.previous_hash or '',
        ])
        return sha256(data.encode()).hexdigest()


@dataclass
class PhiAccessEntry:
    """PHI access entry for logging patient data access."""
    user_id: str
    user_role: str
    patient_id: str
    action: AuditAction
    resource_type: str
    resource_id: str
    phi_fields: List[str]
    ip_address: str
    user_agent: Optional[str] = None
    result: AuditResult = AuditResult.SUCCESS
    error_code: Optional[str] = None


@dataclass
class AuthenticationEntry:
    """Authentication event entry."""
    user_id: str
    action: AuditAction
    auth_method: str
    ip_address: str
    user_agent: Optional[str] = None
    result: AuditResult = AuditResult.SUCCESS
    error_code: Optional[str] = None


@dataclass
class SystemEventEntry:
    """System event entry for configuration and security changes."""
    user_id: str
    user_role: str
    action: AuditAction
    resource_type: str
    description: str
    ip_address: str
    result: AuditResult = AuditResult.SUCCESS
    error_code: Optional[str] = None


@dataclass
class IntegrityCheckResult:
    """Result of integrity verification check."""
    is_valid: bool
    total_entries: int
    checked_entries: int
    invalid_entries: List[UUID]
    message: str


class AuditLogRepository(ABC):
    """Repository interface for audit log persistence."""

    @abstractmethod
    async def save(self, entry: AuditLogEntry) -> AuditLogEntry:
        """Save an audit log entry."""
        pass

    @abstractmethod
    async def find_by_user(
        self, user_id: str, start_date: datetime, end_date: datetime
    ) -> List[AuditLogEntry]:
        """Find audit logs by user ID within date range."""
        pass

    @abstractmethod
    async def find_by_patient(
        self, patient_id: str, start_date: datetime, end_date: datetime
    ) -> List[AuditLogEntry]:
        """Find audit logs by patient ID within date range."""
        pass

    @abstractmethod
    async def find_failed_attempts(self, since: datetime) -> List[AuditLogEntry]:
        """Find failed access attempts since given time."""
        pass

    @abstractmethod
    async def find_last_entry(self) -> Optional[AuditLogEntry]:
        """Find the most recent audit log entry."""
        pass

    @abstractmethod
    async def find_all(self, limit: int = 1000) -> List[AuditLogEntry]:
        """Find all audit log entries up to limit."""
        pass

    @abstractmethod
    async def count(self) -> int:
        """Count total audit log entries."""
        pass


class AuditLogger(ABC):
    """HIPAA-compliant audit logger interface."""

    @abstractmethod
    async def log_phi_access(self, entry: PhiAccessEntry) -> AuditLogEntry:
        """Log PHI access event."""
        pass

    @abstractmethod
    async def log_authentication(self, entry: AuthenticationEntry) -> AuditLogEntry:
        """Log authentication event."""
        pass

    @abstractmethod
    async def log_system_event(self, entry: SystemEventEntry) -> AuditLogEntry:
        """Log system security event."""
        pass

    @abstractmethod
    async def query_by_user(
        self, user_id: str, start_date: datetime, end_date: datetime
    ) -> List[AuditLogEntry]:
        """Query audit logs by user."""
        pass

    @abstractmethod
    async def query_by_patient(
        self, patient_id: str, start_date: datetime, end_date: datetime
    ) -> List[AuditLogEntry]:
        """Query audit logs by patient."""
        pass

    @abstractmethod
    async def query_failed_attempts(self, since: datetime) -> List[AuditLogEntry]:
        """Query failed access attempts."""
        pass

    @abstractmethod
    async def verify_integrity(self) -> IntegrityCheckResult:
        """Verify integrity of audit log chain."""
        pass


class HipaaAuditLogger(AuditLogger):
    """Default implementation with tamper-proof hash chain."""

    def __init__(self, repository: AuditLogRepository):
        self.repository = repository

    async def log_phi_access(self, entry: PhiAccessEntry) -> AuditLogEntry:
        """Log PHI access event."""
        return await self._create_and_save_entry(
            user_id=entry.user_id,
            user_role=entry.user_role,
            patient_id=entry.patient_id,
            action=entry.action,
            resource_type=entry.resource_type,
            resource_id=entry.resource_id,
            ip_address=entry.ip_address,
            user_agent=entry.user_agent,
            result=entry.result,
            error_code=entry.error_code,
            phi_fields=entry.phi_fields,
        )

    async def log_authentication(self, entry: AuthenticationEntry) -> AuditLogEntry:
        """Log authentication event."""
        return await self._create_and_save_entry(
            user_id=entry.user_id,
            user_role="AUTHENTICATING",
            action=entry.action,
            resource_type="Authentication",
            description=f"Auth method: {entry.auth_method}",
            ip_address=entry.ip_address,
            user_agent=entry.user_agent,
            result=entry.result,
            error_code=entry.error_code,
        )

    async def log_system_event(self, entry: SystemEventEntry) -> AuditLogEntry:
        """Log system security event."""
        return await self._create_and_save_entry(
            user_id=entry.user_id,
            user_role=entry.user_role,
            action=entry.action,
            resource_type=entry.resource_type,
            description=entry.description,
            ip_address=entry.ip_address,
            result=entry.result,
            error_code=entry.error_code,
        )

    async def query_by_user(
        self, user_id: str, start_date: datetime, end_date: datetime
    ) -> List[AuditLogEntry]:
        """Query audit logs by user."""
        return await self.repository.find_by_user(user_id, start_date, end_date)

    async def query_by_patient(
        self, patient_id: str, start_date: datetime, end_date: datetime
    ) -> List[AuditLogEntry]:
        """Query audit logs by patient."""
        return await self.repository.find_by_patient(patient_id, start_date, end_date)

    async def query_failed_attempts(self, since: datetime) -> List[AuditLogEntry]:
        """Query failed access attempts."""
        return await self.repository.find_failed_attempts(since)

    async def verify_integrity(self) -> IntegrityCheckResult:
        """Verify integrity of audit log chain."""
        entries = await self.repository.find_all(10000)
        total_entries = await self.repository.count()
        invalid_entries: List[UUID] = []

        for i in range(1, len(entries)):
            current = entries[i]
            previous = entries[i - 1]

            # Verify hash chain
            if current.previous_hash != previous.entry_hash:
                invalid_entries.append(current.id)

            # Verify entry hash
            calculated_hash = AuditLogEntry.calculate_hash(current)
            if current.entry_hash != calculated_hash:
                invalid_entries.append(current.id)

        return IntegrityCheckResult(
            is_valid=len(invalid_entries) == 0,
            total_entries=total_entries,
            checked_entries=len(entries),
            invalid_entries=invalid_entries,
            message=(
                "All audit log entries verified successfully"
                if len(invalid_entries) == 0
                else f"Found {len(invalid_entries)} tampered entries"
            ),
        )

    async def _create_and_save_entry(
        self,
        user_id: str,
        user_role: str,
        action: AuditAction,
        ip_address: str,
        result: AuditResult,
        patient_id: Optional[str] = None,
        resource_type: Optional[str] = None,
        resource_id: Optional[str] = None,
        user_agent: Optional[str] = None,
        location: Optional[str] = None,
        error_code: Optional[str] = None,
        phi_fields: Optional[List[str]] = None,
        description: Optional[str] = None,
    ) -> AuditLogEntry:
        """Create and save an audit log entry with hash chain."""
        # Get previous entry for hash chain
        previous_entry = await self.repository.find_last_entry()

        # Create entry with temporary hash
        entry = AuditLogEntry(
            id=uuid4(),
            timestamp=datetime.utcnow(),
            user_id=user_id,
            user_role=user_role,
            patient_id=patient_id,
            action=action,
            resource_type=resource_type,
            resource_id=resource_id,
            ip_address=ip_address,
            user_agent=user_agent,
            location=location,
            result=result,
            error_code=error_code,
            phi_fields=phi_fields or [],
            description=description,
            previous_hash=previous_entry.entry_hash if previous_entry else None,
            entry_hash="",  # Temporary
        )

        # Calculate and set hash
        entry.entry_hash = AuditLogEntry.calculate_hash(entry)

        # Save entry
        return await self.repository.save(entry)


# Example SQLAlchemy model for audit log persistence
"""
from sqlalchemy import Column, String, DateTime, Enum as SQLEnum, JSON, Text
from sqlalchemy.dialects.postgresql import UUID
from sqlalchemy.ext.declarative import declarative_base

Base = declarative_base()

class AuditLogModel(Base):
    __tablename__ = 'audit_logs'

    id = Column(UUID(as_uuid=True), primary_key=True)
    timestamp = Column(DateTime, nullable=False, index=True)
    user_id = Column(String, nullable=False, index=True)
    user_role = Column(String, nullable=False)
    patient_id = Column(String, index=True)
    action = Column(SQLEnum(AuditAction), nullable=False, index=True)
    resource_type = Column(String)
    resource_id = Column(String)
    ip_address = Column(String, nullable=False)
    user_agent = Column(String)
    location = Column(String)
    result = Column(SQLEnum(AuditResult), nullable=False, index=True)
    error_code = Column(String)
    phi_fields = Column(JSON)
    description = Column(Text)
    previous_hash = Column(String)
    entry_hash = Column(String, nullable=False)
"""
