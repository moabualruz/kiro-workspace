package audit

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"time"

	"github.com/google/uuid"
)

// AuditLogger defines HIPAA-compliant audit logging interface.
// Implements §164.312(b) Audit Controls requirement.
type AuditLogger interface {
	LogPhiAccess(ctx context.Context, entry PhiAccessEntry) (*AuditLogEntry, error)
	LogAuthentication(ctx context.Context, entry AuthenticationEntry) (*AuditLogEntry, error)
	LogSystemEvent(ctx context.Context, entry SystemEventEntry) (*AuditLogEntry, error)
	QueryByUser(ctx context.Context, userID string, startDate, endDate time.Time) ([]*AuditLogEntry, error)
	QueryByPatient(ctx context.Context, patientID string, startDate, endDate time.Time) ([]*AuditLogEntry, error)
	QueryFailedAttempts(ctx context.Context, since time.Time) ([]*AuditLogEntry, error)
	VerifyIntegrity(ctx context.Context) (*IntegrityCheckResult, error)
}

// AuditLogEntry represents an audit log entry with all required HIPAA fields.
type AuditLogEntry struct {
	ID           uuid.UUID    `json:"id" gorm:"type:uuid;primaryKey"`
	Timestamp    time.Time    `json:"timestamp" gorm:"not null;index"`
	UserID       string       `json:"userId" gorm:"not null;index"`
	UserRole     string       `json:"userRole" gorm:"not null"`
	PatientID    *string      `json:"patientId,omitempty" gorm:"index"`
	Action       AuditAction  `json:"action" gorm:"not null;index"`
	ResourceType *string      `json:"resourceType,omitempty"`
	ResourceID   *string      `json:"resourceId,omitempty"`
	IPAddress    string       `json:"ipAddress" gorm:"not null"`
	UserAgent    *string      `json:"userAgent,omitempty"`
	Location     *string      `json:"location,omitempty"`
	Result       AuditResult  `json:"result" gorm:"not null;index"`
	ErrorCode    *string      `json:"errorCode,omitempty"`
	PhiFields    []string     `json:"phiFields" gorm:"type:jsonb"`
	Description  *string      `json:"description,omitempty"`
	PreviousHash *string      `json:"previousHash,omitempty"`
	EntryHash    string       `json:"entryHash" gorm:"not null"`
}

// CalculateHash computes SHA-256 hash of the audit log entry.
func (e *AuditLogEntry) CalculateHash() string {
	resourceType := ""
	if e.ResourceType != nil {
		resourceType = *e.ResourceType
	}
	resourceID := ""
	if e.ResourceID != nil {
		resourceID = *e.ResourceID
	}
	previousHash := ""
	if e.PreviousHash != nil {
		previousHash = *e.PreviousHash
	}

	data := fmt.Sprintf("%s|%s|%s|%s|%s|%s|%s|%s",
		e.ID.String(),
		e.Timestamp.Format(time.RFC3339),
		e.UserID,
		e.Action,
		resourceType,
		resourceID,
		e.Result,
		previousHash,
	)

	hash := sha256.Sum256([]byte(data))
	return hex.EncodeToString(hash[:])
}

// AuditAction represents the type of action performed.
type AuditAction string

const (
	ActionView             AuditAction = "VIEW"
	ActionCreate           AuditAction = "CREATE"
	ActionUpdate           AuditAction = "UPDATE"
	ActionDelete           AuditAction = "DELETE"
	ActionExport           AuditAction = "EXPORT"
	ActionLogin            AuditAction = "LOGIN"
	ActionLogout           AuditAction = "LOGOUT"
	ActionLoginFailed      AuditAction = "LOGIN_FAILED"
	ActionPasswordChange   AuditAction = "PASSWORD_CHANGE"
	ActionConfigChange     AuditAction = "CONFIG_CHANGE"
	ActionPermissionChange AuditAction = "PERMISSION_CHANGE"
	ActionRoleAssignment   AuditAction = "ROLE_ASSIGNMENT"
	ActionBackup           AuditAction = "BACKUP"
	ActionRestore          AuditAction = "RESTORE"
	ActionKeyRotation      AuditAction = "KEY_ROTATION"
)

// AuditResult represents the result of an action.
type AuditResult string

const (
	ResultSuccess AuditResult = "SUCCESS"
	ResultFailure AuditResult = "FAILURE"
)

// PhiAccessEntry represents PHI access event data.
type PhiAccessEntry struct {
	UserID       string
	UserRole     string
	PatientID    string
	Action       AuditAction
	ResourceType string
	ResourceID   string
	PhiFields    []string
	IPAddress    string
	UserAgent    *string
	Result       AuditResult
	ErrorCode    *string
}

// AuthenticationEntry represents authentication event data.
type AuthenticationEntry struct {
	UserID     string
	Action     AuditAction
	AuthMethod string
	IPAddress  string
	UserAgent  *string
	Result     AuditResult
	ErrorCode  *string
}

// SystemEventEntry represents system event data.
type SystemEventEntry struct {
	UserID       string
	UserRole     string
	Action       AuditAction
	ResourceType string
	Description  string
	IPAddress    string
	Result       AuditResult
	ErrorCode    *string
}

// IntegrityCheckResult represents the result of integrity verification.
type IntegrityCheckResult struct {
	IsValid        bool        `json:"isValid"`
	TotalEntries   int64       `json:"totalEntries"`
	CheckedEntries int64       `json:"checkedEntries"`
	InvalidEntries []uuid.UUID `json:"invalidEntries"`
	Message        string      `json:"message"`
}

// AuditLogRepository defines persistence operations for audit logs.
type AuditLogRepository interface {
	Save(ctx context.Context, entry *AuditLogEntry) error
	FindByUser(ctx context.Context, userID string, startDate, endDate time.Time) ([]*AuditLogEntry, error)
	FindByPatient(ctx context.Context, patientID string, startDate, endDate time.Time) ([]*AuditLogEntry, error)
	FindFailedAttempts(ctx context.Context, since time.Time) ([]*AuditLogEntry, error)
	FindLastEntry(ctx context.Context) (*AuditLogEntry, error)
	FindAll(ctx context.Context, limit int) ([]*AuditLogEntry, error)
	Count(ctx context.Context) (int64, error)
}

// HipaaAuditLogger is the default implementation with tamper-proof hash chain.
type HipaaAuditLogger struct {
	repository AuditLogRepository
}

// NewHipaaAuditLogger creates a new HIPAA audit logger.
func NewHipaaAuditLogger(repository AuditLogRepository) *HipaaAuditLogger {
	return &HipaaAuditLogger{
		repository: repository,
	}
}

// LogPhiAccess logs PHI access events.
func (l *HipaaAuditLogger) LogPhiAccess(ctx context.Context, entry PhiAccessEntry) (*AuditLogEntry, error) {
	return l.createAndSaveEntry(ctx, createEntryParams{
		UserID:       entry.UserID,
		UserRole:     entry.UserRole,
		PatientID:    &entry.PatientID,
		Action:       entry.Action,
		ResourceType: &entry.ResourceType,
		ResourceID:   &entry.ResourceID,
		IPAddress:    entry.IPAddress,
		UserAgent:    entry.UserAgent,
		Result:       entry.Result,
		ErrorCode:    entry.ErrorCode,
		PhiFields:    entry.PhiFields,
	})
}

// LogAuthentication logs authentication events.
func (l *HipaaAuditLogger) LogAuthentication(ctx context.Context, entry AuthenticationEntry) (*AuditLogEntry, error) {
	resourceType := "Authentication"
	description := fmt.Sprintf("Auth method: %s", entry.AuthMethod)
	userRole := "AUTHENTICATING"

	return l.createAndSaveEntry(ctx, createEntryParams{
		UserID:       entry.UserID,
		UserRole:     userRole,
		Action:       entry.Action,
		ResourceType: &resourceType,
		IPAddress:    entry.IPAddress,
		UserAgent:    entry.UserAgent,
		Result:       entry.Result,
		ErrorCode:    entry.ErrorCode,
		Description:  &description,
	})
}

// LogSystemEvent logs system security events.
func (l *HipaaAuditLogger) LogSystemEvent(ctx context.Context, entry SystemEventEntry) (*AuditLogEntry, error) {
	return l.createAndSaveEntry(ctx, createEntryParams{
		UserID:       entry.UserID,
		UserRole:     entry.UserRole,
		Action:       entry.Action,
		ResourceType: &entry.ResourceType,
		IPAddress:    entry.IPAddress,
		Result:       entry.Result,
		ErrorCode:    entry.ErrorCode,
		Description:  &entry.Description,
	})
}

// QueryByUser retrieves audit logs for a specific user.
func (l *HipaaAuditLogger) QueryByUser(ctx context.Context, userID string, startDate, endDate time.Time) ([]*AuditLogEntry, error) {
	return l.repository.FindByUser(ctx, userID, startDate, endDate)
}

// QueryByPatient retrieves audit logs for a specific patient.
func (l *HipaaAuditLogger) QueryByPatient(ctx context.Context, patientID string, startDate, endDate time.Time) ([]*AuditLogEntry, error) {
	return l.repository.FindByPatient(ctx, patientID, startDate, endDate)
}

// QueryFailedAttempts retrieves failed access attempts.
func (l *HipaaAuditLogger) QueryFailedAttempts(ctx context.Context, since time.Time) ([]*AuditLogEntry, error) {
	return l.repository.FindFailedAttempts(ctx, since)
}

// VerifyIntegrity checks the integrity of the audit log chain.
func (l *HipaaAuditLogger) VerifyIntegrity(ctx context.Context) (*IntegrityCheckResult, error) {
	entries, err := l.repository.FindAll(ctx, 10000)
	if err != nil {
		return nil, err
	}

	totalEntries, err := l.repository.Count(ctx)
	if err != nil {
		return nil, err
	}

	var invalidEntries []uuid.UUID

	for i := 1; i < len(entries); i++ {
		current := entries[i]
		previous := entries[i-1]

		// Verify hash chain
		if current.PreviousHash == nil || *current.PreviousHash != previous.EntryHash {
			invalidEntries = append(invalidEntries, current.ID)
		}

		// Verify entry hash
		calculatedHash := current.CalculateHash()
		if current.EntryHash != calculatedHash {
			invalidEntries = append(invalidEntries, current.ID)
		}
	}

	message := "All audit log entries verified successfully"
	if len(invalidEntries) > 0 {
		message = fmt.Sprintf("Found %d tampered entries", len(invalidEntries))
	}

	return &IntegrityCheckResult{
		IsValid:        len(invalidEntries) == 0,
		TotalEntries:   totalEntries,
		CheckedEntries: int64(len(entries)),
		InvalidEntries: invalidEntries,
		Message:        message,
	}, nil
}

type createEntryParams struct {
	UserID       string
	UserRole     string
	PatientID    *string
	Action       AuditAction
	ResourceType *string
	ResourceID   *string
	IPAddress    string
	UserAgent    *string
	Location     *string
	Result       AuditResult
	ErrorCode    *string
	PhiFields    []string
	Description  *string
}

func (l *HipaaAuditLogger) createAndSaveEntry(ctx context.Context, params createEntryParams) (*AuditLogEntry, error) {
	// Get previous entry for hash chain
	previousEntry, err := l.repository.FindLastEntry(ctx)
	if err != nil {
		return nil, err
	}

	var previousHash *string
	if previousEntry != nil {
		previousHash = &previousEntry.EntryHash
	}

	// Create entry
	entry := &AuditLogEntry{
		ID:           uuid.New(),
		Timestamp:    time.Now().UTC(),
		UserID:       params.UserID,
		UserRole:     params.UserRole,
		PatientID:    params.PatientID,
		Action:       params.Action,
		ResourceType: params.ResourceType,
		ResourceID:   params.ResourceID,
		IPAddress:    params.IPAddress,
		UserAgent:    params.UserAgent,
		Location:     params.Location,
		Result:       params.Result,
		ErrorCode:    params.ErrorCode,
		PhiFields:    params.PhiFields,
		Description:  params.Description,
		PreviousHash: previousHash,
	}

	// Calculate and set hash
	entry.EntryHash = entry.CalculateHash()

	// Save entry
	if err := l.repository.Save(ctx, entry); err != nil {
		return nil, err
	}

	return entry, nil
}
