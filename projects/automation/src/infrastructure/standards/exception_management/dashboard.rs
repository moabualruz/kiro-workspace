use crate::infrastructure::standards::exception_management::{
    ExceptionManagementResult, ExceptionRequest, RequestStatus,
};
use serde::{Deserialize, Serialize};

/// Dashboard view of a pending exception request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingRequestDashboardItem {
    /// Request ID
    pub request_id: String,
    /// Developer ID who submitted the request
    pub developer_id: String,
    /// Standard ID that the exception is for
    pub standard_id: String,
    /// Standard name
    pub standard_name: String,
    /// Rationale for the exception
    pub rationale: String,
    /// Exception scope
    pub scope: String,
    /// Exception duration
    pub duration: String,
    /// File path where the violation occurred
    pub file_path: String,
    /// Line number where the violation occurred
    pub line_number: usize,
    /// Request creation timestamp
    pub created_at: String,
}

impl PendingRequestDashboardItem {
    /// Create a dashboard item from an exception request
    pub fn from_request(request: &ExceptionRequest) -> Self {
        Self {
            request_id: request.id.clone(),
            developer_id: request.developer_id.clone(),
            standard_id: request.standard_id.clone(),
            standard_name: request.standard_name.clone(),
            rationale: request.rationale.clone(),
            scope: request.scope.to_string(),
            duration: request.duration.to_string(),
            file_path: request.violation_location.file.clone(),
            line_number: request.violation_location.line,
            created_at: request.created_at.to_rfc3339(),
        }
    }
}

/// Dashboard query parameters
#[derive(Debug, Clone)]
pub struct DashboardQuery {
    /// Filter by workspace ID
    pub workspace_id: String,
    /// Optional filter by developer ID
    pub developer_id: Option<String>,
    /// Optional filter by standard ID
    pub standard_id: Option<String>,
    /// Optional limit on number of results
    pub limit: Option<usize>,
    /// Optional offset for pagination
    pub offset: Option<usize>,
}

/// Dashboard service for viewing pending requests
pub trait ExceptionDashboard {
    /// Get pending requests for a workspace
    fn get_pending_requests(
        &self,
        query: &DashboardQuery,
    ) -> ExceptionManagementResult<Vec<PendingRequestDashboardItem>>;

    /// Get a specific pending request
    fn get_pending_request(
        &self,
        request_id: &str,
    ) -> ExceptionManagementResult<Option<PendingRequestDashboardItem>>;

    /// Get count of pending requests for a workspace
    fn get_pending_count(&self, workspace_id: &str) -> ExceptionManagementResult<usize>;
}

/// Default implementation of ExceptionDashboard
pub struct DefaultExceptionDashboard {
    request_repository: std::sync::Arc<
        dyn crate::infrastructure::standards::exception_management::ExceptionRequestRepository,
    >,
}

impl DefaultExceptionDashboard {
    /// Create a new dashboard service
    pub fn new(
        request_repository: std::sync::Arc<
            dyn crate::infrastructure::standards::exception_management::ExceptionRequestRepository,
        >,
    ) -> Self {
        Self { request_repository }
    }
}

impl ExceptionDashboard for DefaultExceptionDashboard {
    fn get_pending_requests(
        &self,
        query: &DashboardQuery,
    ) -> ExceptionManagementResult<Vec<PendingRequestDashboardItem>> {
        // Get all pending requests for the workspace
        let mut requests = self
            .request_repository
            .get_pending_by_workspace(&query.workspace_id)?;

        // Filter by developer ID if provided
        if let Some(developer_id) = &query.developer_id {
            requests.retain(|r| r.developer_id == *developer_id);
        }

        // Filter by standard ID if provided
        if let Some(standard_id) = &query.standard_id {
            requests.retain(|r| r.standard_id == *standard_id);
        }

        // Sort by creation time (newest first)
        requests.sort_by_key(|a| std::cmp::Reverse(a.created_at));

        // Apply offset
        let offset = query.offset.unwrap_or(0);
        if offset > requests.len() {
            return Ok(Vec::new());
        }
        requests = requests.into_iter().skip(offset).collect();

        // Apply limit
        if let Some(limit) = query.limit {
            requests.truncate(limit);
        }

        // Convert to dashboard items
        let items = requests
            .iter()
            .map(PendingRequestDashboardItem::from_request)
            .collect();

        Ok(items)
    }

    fn get_pending_request(
        &self,
        request_id: &str,
    ) -> ExceptionManagementResult<Option<PendingRequestDashboardItem>> {
        let request = self.request_repository.get_by_id(request_id)?;

        match request {
            Some(req) => {
                // Check if the request is pending
                if matches!(req.status, RequestStatus::Pending) {
                    Ok(Some(PendingRequestDashboardItem::from_request(&req)))
                } else {
                    Ok(None)
                }
            },
            None => Ok(None),
        }
    }

    fn get_pending_count(&self, workspace_id: &str) -> ExceptionManagementResult<usize> {
        let requests = self
            .request_repository
            .get_pending_by_workspace(workspace_id)?;
        Ok(requests.len())
    }
}
