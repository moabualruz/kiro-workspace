use crate::infrastructure::standards::enforcement_types::CodeLocation;
use crate::infrastructure::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionManagementError, ExceptionManagementResult, ExceptionStatus,
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Query parameters for exception queries
#[derive(Debug, Clone)]
pub struct ExceptionQuery {
    pub developer_id: Option<String>,
    pub standard_id: Option<String>,
    pub project_id: Option<String>,
    pub status: Option<ExceptionStatus>,
    pub date_range: Option<DateRange>,
}

/// Date range for filtering
#[derive(Debug, Clone)]
pub struct DateRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl DateRange {
    /// Create a new date range
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Self, String> {
        if start > end {
            return Err("Start date must be before end date".to_string());
        }
        Ok(Self { start, end })
    }

    /// Check if a date is within the range
    pub fn contains(&self, date: DateTime<Utc>) -> bool {
        date >= self.start && date <= self.end
    }
}

/// Registry trait for storing and managing approved exceptions
pub trait ExceptionRegistry: Send + Sync {
    /// Register an approved exception
    fn register_exception(&self, record: &ApprovedExceptionRecord)
        -> ExceptionManagementResult<()>;

    /// Get all active exceptions for a workspace
    fn get_active_exceptions(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;

    /// Find exceptions matching a violation
    fn find_matching_exceptions(
        &self,
        workspace_id: &str,
        standard_id: &str,
        location: &CodeLocation,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;

    /// Query exceptions with filters
    fn query_exceptions(
        &self,
        query: ExceptionQuery,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;

    /// Expire an exception
    fn expire_exception(&self, exception_id: &str) -> ExceptionManagementResult<()>;

    /// Revoke an exception
    fn revoke_exception(&self, exception_id: &str, reason: String)
        -> ExceptionManagementResult<()>;

    /// Check and update expired exceptions
    fn check_expiration(&self) -> ExceptionManagementResult<()>;

    /// Get exception by ID
    fn get_by_id(
        &self,
        exception_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>>;

    /// Get all exceptions for a developer
    fn get_by_developer(
        &self,
        developer_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;

    /// Get all exceptions for a standard
    fn get_by_standard(
        &self,
        standard_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;

    /// Get exception history (all versions including expired/revoked)
    fn get_history(
        &self,
        exception_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;
}

/// In-memory implementation of ExceptionRegistry
pub struct InMemoryExceptionRegistry {
    exceptions: Arc<RwLock<HashMap<String, ApprovedExceptionRecord>>>,
    history: Arc<RwLock<HashMap<String, Vec<ApprovedExceptionRecord>>>>,
}

impl InMemoryExceptionRegistry {
    /// Create a new in-memory registry
    pub fn new() -> Self {
        Self {
            exceptions: Arc::new(RwLock::new(HashMap::new())),
            history: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryExceptionRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ExceptionRegistry for InMemoryExceptionRegistry {
    fn register_exception(
        &self,
        record: &ApprovedExceptionRecord,
    ) -> ExceptionManagementResult<()> {
        let mut exceptions = self.exceptions.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire write lock: {}", e))
        })?;

        if exceptions.contains_key(&record.id) {
            return Err(ExceptionManagementError::StorageError(format!(
                "Exception with ID {} already exists",
                record.id
            )));
        }

        // Store in history
        let mut history = self.history.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!(
                "Failed to acquire write lock for history: {}",
                e
            ))
        })?;

        history
            .entry(record.id.clone())
            .or_insert_with(Vec::new)
            .push(record.clone());

        exceptions.insert(record.id.clone(), record.clone());
        Ok(())
    }

    fn get_active_exceptions(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        let exceptions = self.exceptions.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = exceptions
            .values()
            .filter(|e| e.workspace_id == workspace_id && e.is_active())
            .cloned()
            .collect();

        Ok(result)
    }

    fn find_matching_exceptions(
        &self,
        workspace_id: &str,
        standard_id: &str,
        location: &CodeLocation,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        let exceptions = self.exceptions.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = exceptions
            .values()
            .filter(|e| {
                e.workspace_id == workspace_id
                    && e.standard_id == standard_id
                    && e.is_active()
                    && e.scope.matches(&location.file)
            })
            .cloned()
            .collect();

        Ok(result)
    }

    fn query_exceptions(
        &self,
        query: ExceptionQuery,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        let exceptions = self.exceptions.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = exceptions
            .values()
            .filter(|e| {
                // Filter by developer_id if specified
                if let Some(ref dev_id) = query.developer_id {
                    if e.developer_id != *dev_id {
                        return false;
                    }
                }

                // Filter by standard_id if specified
                if let Some(ref std_id) = query.standard_id {
                    if e.standard_id != *std_id {
                        return false;
                    }
                }

                // Filter by project_id if specified
                if let Some(ref proj_id) = query.project_id {
                    if !e.violation_location.file.contains(proj_id) {
                        return false;
                    }
                }

                // Filter by status if specified
                if let Some(ref status) = query.status {
                    if e.status != *status {
                        return false;
                    }
                }

                // Filter by date range if specified
                if let Some(ref range) = query.date_range {
                    if !range.contains(e.approval_timestamp) {
                        return false;
                    }
                }

                true
            })
            .cloned()
            .collect();

        Ok(result)
    }

    fn expire_exception(&self, exception_id: &str) -> ExceptionManagementResult<()> {
        let mut exceptions = self.exceptions.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire write lock: {}", e))
        })?;

        let exception = exceptions.get_mut(exception_id).ok_or_else(|| {
            ExceptionManagementError::NotFound(format!(
                "Exception with ID {} not found",
                exception_id
            ))
        })?;

        if exception.status != ExceptionStatus::Active {
            return Err(ExceptionManagementError::InvalidStatusTransition(format!(
                "Cannot expire exception with status {:?}",
                exception.status
            )));
        }

        exception.status = ExceptionStatus::Expired;
        exception.updated_at = Utc::now();

        // Update history
        let mut history = self.history.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!(
                "Failed to acquire write lock for history: {}",
                e
            ))
        })?;

        if let Some(history_vec) = history.get_mut(exception_id) {
            history_vec.push(exception.clone());
        }

        Ok(())
    }

    fn revoke_exception(
        &self,
        exception_id: &str,
        reason: String,
    ) -> ExceptionManagementResult<()> {
        let mut exceptions = self.exceptions.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire write lock: {}", e))
        })?;

        let exception = exceptions.get_mut(exception_id).ok_or_else(|| {
            ExceptionManagementError::NotFound(format!(
                "Exception with ID {} not found",
                exception_id
            ))
        })?;

        if exception.status != ExceptionStatus::Active {
            return Err(ExceptionManagementError::InvalidStatusTransition(format!(
                "Cannot revoke exception with status {:?}",
                exception.status
            )));
        }

        exception.status = ExceptionStatus::Revoked(reason);
        exception.updated_at = Utc::now();

        // Update history
        let mut history = self.history.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!(
                "Failed to acquire write lock for history: {}",
                e
            ))
        })?;

        if let Some(history_vec) = history.get_mut(exception_id) {
            history_vec.push(exception.clone());
        }

        Ok(())
    }

    fn check_expiration(&self) -> ExceptionManagementResult<()> {
        let mut exceptions = self.exceptions.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire write lock: {}", e))
        })?;

        let now = Utc::now();
        let mut history = self.history.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!(
                "Failed to acquire write lock for history: {}",
                e
            ))
        })?;

        for exception in exceptions.values_mut() {
            if exception.status == ExceptionStatus::Active && exception.duration.is_expired() {
                exception.status = ExceptionStatus::Expired;
                exception.updated_at = now;

                if let Some(history_vec) = history.get_mut(&exception.id) {
                    history_vec.push(exception.clone());
                }
            }
        }

        Ok(())
    }

    fn get_by_id(
        &self,
        exception_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>> {
        let exceptions = self.exceptions.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        Ok(exceptions.get(exception_id).cloned())
    }

    fn get_by_developer(
        &self,
        developer_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        let exceptions = self.exceptions.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = exceptions
            .values()
            .filter(|e| e.developer_id == developer_id)
            .cloned()
            .collect();

        Ok(result)
    }

    fn get_by_standard(
        &self,
        standard_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        let exceptions = self.exceptions.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = exceptions
            .values()
            .filter(|e| e.standard_id == standard_id)
            .cloned()
            .collect();

        Ok(result)
    }

    fn get_history(
        &self,
        exception_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        let history = self.history.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        Ok(history.get(exception_id).cloned().unwrap_or_default())
    }
}
