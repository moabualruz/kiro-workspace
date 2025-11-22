use crate::infrastructure::standards::exception_management::{
    ExceptionManagementError, ExceptionManagementResult, ExceptionRequest,
};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Repository trait for storing and retrieving exception requests
pub trait ExceptionRequestRepository: Send + Sync {
    /// Store an exception request
    fn store(&self, request: &ExceptionRequest) -> ExceptionManagementResult<()>;

    /// Retrieve an exception request by ID
    fn get_by_id(&self, id: &str) -> ExceptionManagementResult<Option<ExceptionRequest>>;

    /// Retrieve all exception requests for a developer
    fn get_by_developer(
        &self,
        developer_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>>;

    /// Retrieve all exception requests for a workspace
    fn get_by_workspace(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>>;

    /// Retrieve all pending exception requests for a workspace
    fn get_pending_by_workspace(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>>;

    /// Update an exception request
    fn update(&self, request: &ExceptionRequest) -> ExceptionManagementResult<()>;

    /// Delete an exception request
    fn delete(&self, id: &str) -> ExceptionManagementResult<()>;
}

/// In-memory implementation of ExceptionRequestRepository for testing
pub struct InMemoryExceptionRequestRepository {
    requests: Arc<RwLock<HashMap<String, ExceptionRequest>>>,
}

impl InMemoryExceptionRequestRepository {
    /// Create a new in-memory repository
    pub fn new() -> Self {
        Self {
            requests: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryExceptionRequestRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl ExceptionRequestRepository for InMemoryExceptionRequestRepository {
    fn store(&self, request: &ExceptionRequest) -> ExceptionManagementResult<()> {
        let mut requests = self.requests.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire write lock: {}", e))
        })?;

        if requests.contains_key(&request.id) {
            return Err(ExceptionManagementError::StorageError(format!(
                "Exception request with ID {} already exists",
                request.id
            )));
        }

        requests.insert(request.id.clone(), request.clone());
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> ExceptionManagementResult<Option<ExceptionRequest>> {
        let requests = self.requests.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        Ok(requests.get(id).cloned())
    }

    fn get_by_developer(
        &self,
        developer_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>> {
        let requests = self.requests.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = requests
            .values()
            .filter(|r| r.developer_id == developer_id)
            .cloned()
            .collect();

        Ok(result)
    }

    fn get_by_workspace(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>> {
        let requests = self.requests.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = requests
            .values()
            .filter(|r| r.workspace_id == workspace_id)
            .cloned()
            .collect();

        Ok(result)
    }

    fn get_pending_by_workspace(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>> {
        let requests = self.requests.read().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire read lock: {}", e))
        })?;

        let result = requests
            .values()
            .filter(|r| {
                r.workspace_id == workspace_id
                    && matches!(r.status, crate::infrastructure::standards::exception_management::RequestStatus::Pending)
            })
            .cloned()
            .collect();

        Ok(result)
    }

    fn update(&self, request: &ExceptionRequest) -> ExceptionManagementResult<()> {
        let mut requests = self.requests.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire write lock: {}", e))
        })?;

        if !requests.contains_key(&request.id) {
            return Err(ExceptionManagementError::NotFound(format!(
                "Exception request with ID {} not found",
                request.id
            )));
        }

        requests.insert(request.id.clone(), request.clone());
        Ok(())
    }

    fn delete(&self, id: &str) -> ExceptionManagementResult<()> {
        let mut requests = self.requests.write().map_err(|e| {
            ExceptionManagementError::StorageError(format!("Failed to acquire write lock: {}", e))
        })?;

        if requests.remove(id).is_none() {
            return Err(ExceptionManagementError::NotFound(format!(
                "Exception request with ID {} not found",
                id
            )));
        }

        Ok(())
    }
}
