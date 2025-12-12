use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use std::fmt;
use uuid::Uuid;

/// HIPAA-compliant audit logger for tracking PHI access and security events.
/// Implements §164.312(b) Audit Controls requirement.
#[async_trait::async_trait]
pub trait AuditLogger: Send + Sync {
    async fn log_phi_access(&self, entry: PhiAccessEntry) -> Result<AuditLogEntry, AuditError>;
    async fn log_authentication(&self, entry: AuthenticationEntry) -> Result<AuditLogEntry, AuditError>;
    async fn log_system_event(&self, entry: SystemEventEntry) -> Result<AuditLogEntry, AuditError>;
    async fn query_by_user(&self, user_id: &str, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError>;
    async fn query_by_patient(&self, patient_id: &str, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError>;
    async fn query_failed_attempts(&self, since: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError>;
    async fn verify_integrity(&self) -> Result<IntegrityCheckResult, AuditError>;
}

/// Audit log entry with all required HIPAA fields.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLogEntry {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub user_id: String,
    pub user_role: String,
    pub patient_id: Option<String>,
    pub action: AuditAction,
    pub resource_type: Option<String>,
    pub resource_id: Option<String>,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub location: Option<String>,
    pub result: AuditResult,
    pub error_code: Option<String>,
    #[sqlx(json)]
    pub phi_fields: Vec<String>,
    pub description: Option<String>,
    pub previous_hash: Option<String>,
    pub entry_hash: String,
}

impl AuditLogEntry {
    pub fn calculate_hash(&self) -> String {
        let data = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.id,
            self.timestamp.to_rfc3339(),
            self.user_id,
            self.action,
            self.resource_type.as_deref().unwrap_or(""),
            self.resource_id.as_deref().unwrap_or(""),
            self.result,
            self.previous_hash.as_deref().unwrap_or("")
        );

        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        format!("{:x}", hasher.finalize())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_action", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuditAction {
    View,
    Create,
    Update,
    Delete,
    Export,
    Login,
    Logout,
    LoginFailed,
    PasswordChange,
    ConfigChange,
    PermissionChange,
    RoleAssignment,
    Backup,
    Restore,
    KeyRotation,
}

impl fmt::Display for AuditAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_result", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuditResult {
    Success,
    Failure,
}

impl fmt::Display for AuditResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// PHI access entry for logging patient data access.
#[derive(Debug, Clone)]
pub struct PhiAccessEntry {
    pub user_id: String,
    pub user_role: String,
    pub patient_id: String,
    pub action: AuditAction,
    pub resource_type: String,
    pub resource_id: String,
    pub phi_fields: Vec<String>,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub result: AuditResult,
    pub error_code: Option<String>,
}

/// Authentication event entry.
#[derive(Debug, Clone)]
pub struct AuthenticationEntry {
    pub user_id: String,
    pub action: AuditAction,
    pub auth_method: String,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub result: AuditResult,
    pub error_code: Option<String>,
}

/// System event entry for configuration and security changes.
#[derive(Debug, Clone)]
pub struct SystemEventEntry {
    pub user_id: String,
    pub user_role: String,
    pub action: AuditAction,
    pub resource_type: String,
    pub description: String,
    pub ip_address: String,
    pub result: AuditResult,
    pub error_code: Option<String>,
}

/// Result of integrity verification check.
#[derive(Debug, Clone, Serialize)]
pub struct IntegrityCheckResult {
    pub is_valid: bool,
    pub total_entries: i64,
    pub checked_entries: i64,
    pub invalid_entries: Vec<Uuid>,
    pub message: String,
}

/// Repository trait for audit log persistence.
#[async_trait::async_trait]
pub trait AuditLogRepository: Send + Sync {
    async fn save(&self, entry: &AuditLogEntry) -> Result<AuditLogEntry, AuditError>;
    async fn find_by_user(&self, user_id: &str, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError>;
    async fn find_by_patient(&self, patient_id: &str, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError>;
    async fn find_failed_attempts(&self, since: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError>;
    async fn find_last_entry(&self) -> Result<Option<AuditLogEntry>, AuditError>;
    async fn find_all(&self, limit: i64) -> Result<Vec<AuditLogEntry>, AuditError>;
    async fn count(&self) -> Result<i64, AuditError>;
}

/// Default implementation of HIPAA audit logger with tamper-proof hash chain.
pub struct HipaaAuditLogger<R: AuditLogRepository> {
    repository: R,
}

impl<R: AuditLogRepository> HipaaAuditLogger<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    async fn create_and_save_entry(
        &self,
        user_id: String,
        user_role: String,
        patient_id: Option<String>,
        action: AuditAction,
        resource_type: Option<String>,
        resource_id: Option<String>,
        ip_address: String,
        user_agent: Option<String>,
        location: Option<String>,
        result: AuditResult,
        error_code: Option<String>,
        phi_fields: Vec<String>,
        description: Option<String>,
    ) -> Result<AuditLogEntry, AuditError> {
        // Get previous entry for hash chain
        let previous_entry = self.repository.find_last_entry().await?;

        // Create entry with temporary hash
        let mut entry = AuditLogEntry {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            user_id,
            user_role,
            patient_id,
            action,
            resource_type,
            resource_id,
            ip_address,
            user_agent,
            location,
            result,
            error_code,
            phi_fields,
            description,
            previous_hash: previous_entry.as_ref().map(|e| e.entry_hash.clone()),
            entry_hash: String::new(),
        };

        // Calculate and set hash
        entry.entry_hash = entry.calculate_hash();

        // Save entry
        self.repository.save(&entry).await
    }
}

#[async_trait::async_trait]
impl<R: AuditLogRepository> AuditLogger for HipaaAuditLogger<R> {
    async fn log_phi_access(&self, entry: PhiAccessEntry) -> Result<AuditLogEntry, AuditError> {
        self.create_and_save_entry(
            entry.user_id,
            entry.user_role,
            Some(entry.patient_id),
            entry.action,
            Some(entry.resource_type),
            Some(entry.resource_id),
            entry.ip_address,
            entry.user_agent,
            None,
            entry.result,
            entry.error_code,
            entry.phi_fields,
            None,
        )
        .await
    }

    async fn log_authentication(&self, entry: AuthenticationEntry) -> Result<AuditLogEntry, AuditError> {
        self.create_and_save_entry(
            entry.user_id,
            "AUTHENTICATING".to_string(),
            None,
            entry.action,
            Some("Authentication".to_string()),
            None,
            entry.ip_address,
            entry.user_agent,
            None,
            entry.result,
            entry.error_code,
            vec![],
            Some(format!("Auth method: {}", entry.auth_method)),
        )
        .await
    }

    async fn log_system_event(&self, entry: SystemEventEntry) -> Result<AuditLogEntry, AuditError> {
        self.create_and_save_entry(
            entry.user_id,
            entry.user_role,
            None,
            entry.action,
            Some(entry.resource_type),
            None,
            entry.ip_address,
            None,
            None,
            entry.result,
            entry.error_code,
            vec![],
            Some(entry.description),
        )
        .await
    }

    async fn query_by_user(&self, user_id: &str, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError> {
        self.repository.find_by_user(user_id, start_date, end_date).await
    }

    async fn query_by_patient(&self, patient_id: &str, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError> {
        self.repository.find_by_patient(patient_id, start_date, end_date).await
    }

    async fn query_failed_attempts(&self, since: DateTime<Utc>) -> Result<Vec<AuditLogEntry>, AuditError> {
        self.repository.find_failed_attempts(since).await
    }

    async fn verify_integrity(&self) -> Result<IntegrityCheckResult, AuditError> {
        let entries = self.repository.find_all(10000).await?;
        let total_entries = self.repository.count().await?;
        let mut invalid_entries = Vec::new();

        for i in 1..entries.len() {
            let current = &entries[i];
            let previous = &entries[i - 1];

            // Verify hash chain
            if current.previous_hash.as_deref() != Some(&previous.entry_hash) {
                invalid_entries.push(current.id);
            }

            // Verify entry hash
            let calculated_hash = current.calculate_hash();
            if current.entry_hash != calculated_hash {
                invalid_entries.push(current.id);
            }
        }

        Ok(IntegrityCheckResult {
            is_valid: invalid_entries.is_empty(),
            total_entries,
            checked_entries: entries.len() as i64,
            invalid_entries: invalid_entries.clone(),
            message: if invalid_entries.is_empty() {
                "All audit log entries verified successfully".to_string()
            } else {
                format!("Found {} tampered entries", invalid_entries.len())
            },
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Audit log error: {0}")]
    Other(String),
}
