use crate::standards::exception_management::{
    ExceptionManagementError, ExceptionManagementResult, ExceptionRequest, RequestStatus,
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
    request_repository: std::sync::Arc<dyn crate::standards::exception_management::ExceptionRequestRepository>,
}

impl DefaultExceptionDashboard {
    /// Create a new dashboard service
    pub fn new(
        request_repository: std::sync::Arc<dyn crate::standards::exception_management::ExceptionRequestRepository>,
    ) -> Self {
        Self {
            request_repository,
        }
    }
}

impl ExceptionDashboard for DefaultExceptionDashboard {
    fn get_pending_requests(
        &self,
        query: &DashboardQuery,
    ) -> ExceptionManagementResult<Vec<PendingRequestDashboardItem>> {
        // Get all pending requests for the workspace
        let mut requests = self.request_repository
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
        requests.sort_by(|a, b| b.created_at.cmp(&a.created_at));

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
            }
            None => Ok(None),
        }
    }

    fn get_pending_count(&self, workspace_id: &str) -> ExceptionManagementResult<usize> {
        let requests = self.request_repository.get_pending_by_workspace(workspace_id)?;
        Ok(requests.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::exception_management::{
        ExceptionDuration, ExceptionScope, InMemoryExceptionRequestRepository,
        ExceptionRequestRepository,
    };
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_request(id: &str, developer_id: &str, workspace_id: &str, standard_id: &str) -> ExceptionRequest {
        ExceptionRequest::new(
            id.to_string(),
            developer_id.to_string(),
            workspace_id.to_string(),
            standard_id.to_string(),
            format!("Standard {}", standard_id),
            CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        )
    }

    #[test]
    fn test_dashboard_item_from_request() {
        let request = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        let item = PendingRequestDashboardItem::from_request(&request);

        assert_eq!(item.request_id, "req-1");
        assert_eq!(item.developer_id, "dev-1");
        assert_eq!(item.standard_id, "std-1");
        assert_eq!(item.file_path, "src/main.rs");
        assert_eq!(item.line_number, 10);
    }

    #[test]
    fn test_get_pending_requests() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let req1 = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        let req2 = create_test_request("req-2", "dev-2", "ws-1", "std-2");
        let mut req3 = create_test_request("req-3", "dev-1", "ws-1", "std-1");
        req3.status = RequestStatus::Approved;

        repo.store(&req1).unwrap();
        repo.store(&req2).unwrap();
        repo.store(&req3).unwrap();

        let query = DashboardQuery {
            workspace_id: "ws-1".to_string(),
            developer_id: None,
            standard_id: None,
            limit: None,
            offset: None,
        };

        let items = dashboard.get_pending_requests(&query).unwrap();
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn test_get_pending_requests_filter_by_developer() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let req1 = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        let req2 = create_test_request("req-2", "dev-2", "ws-1", "std-2");

        repo.store(&req1).unwrap();
        repo.store(&req2).unwrap();

        let query = DashboardQuery {
            workspace_id: "ws-1".to_string(),
            developer_id: Some("dev-1".to_string()),
            standard_id: None,
            limit: None,
            offset: None,
        };

        let items = dashboard.get_pending_requests(&query).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].developer_id, "dev-1");
    }

    #[test]
    fn test_get_pending_requests_filter_by_standard() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let req1 = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        let req2 = create_test_request("req-2", "dev-2", "ws-1", "std-2");

        repo.store(&req1).unwrap();
        repo.store(&req2).unwrap();

        let query = DashboardQuery {
            workspace_id: "ws-1".to_string(),
            developer_id: None,
            standard_id: Some("std-1".to_string()),
            limit: None,
            offset: None,
        };

        let items = dashboard.get_pending_requests(&query).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].standard_id, "std-1");
    }

    #[test]
    fn test_get_pending_requests_with_limit() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let req1 = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        let req2 = create_test_request("req-2", "dev-2", "ws-1", "std-2");
        let req3 = create_test_request("req-3", "dev-1", "ws-1", "std-1");

        repo.store(&req1).unwrap();
        repo.store(&req2).unwrap();
        repo.store(&req3).unwrap();

        let query = DashboardQuery {
            workspace_id: "ws-1".to_string(),
            developer_id: None,
            standard_id: None,
            limit: Some(2),
            offset: None,
        };

        let items = dashboard.get_pending_requests(&query).unwrap();
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn test_get_pending_requests_with_offset() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let req1 = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        let req2 = create_test_request("req-2", "dev-2", "ws-1", "std-2");
        let req3 = create_test_request("req-3", "dev-1", "ws-1", "std-1");

        repo.store(&req1).unwrap();
        repo.store(&req2).unwrap();
        repo.store(&req3).unwrap();

        let query = DashboardQuery {
            workspace_id: "ws-1".to_string(),
            developer_id: None,
            standard_id: None,
            limit: None,
            offset: Some(1),
        };

        let items = dashboard.get_pending_requests(&query).unwrap();
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn test_get_pending_request() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let request = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        repo.store(&request).unwrap();

        let item = dashboard.get_pending_request("req-1").unwrap();
        assert!(item.is_some());
        assert_eq!(item.unwrap().request_id, "req-1");
    }

    #[test]
    fn test_get_pending_request_not_found() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo);

        let item = dashboard.get_pending_request("nonexistent").unwrap();
        assert!(item.is_none());
    }

    #[test]
    fn test_get_pending_request_not_pending() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let mut request = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        request.status = RequestStatus::Approved;
        repo.store(&request).unwrap();

        let item = dashboard.get_pending_request("req-1").unwrap();
        assert!(item.is_none());
    }

    #[test]
    fn test_get_pending_count() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo.clone());

        let req1 = create_test_request("req-1", "dev-1", "ws-1", "std-1");
        let req2 = create_test_request("req-2", "dev-2", "ws-1", "std-2");
        let mut req3 = create_test_request("req-3", "dev-1", "ws-1", "std-1");
        req3.status = RequestStatus::Approved;

        repo.store(&req1).unwrap();
        repo.store(&req2).unwrap();
        repo.store(&req3).unwrap();

        let count = dashboard.get_pending_count("ws-1").unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn test_get_pending_count_empty() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let dashboard = DefaultExceptionDashboard::new(repo);

        let count = dashboard.get_pending_count("ws-1").unwrap();
        assert_eq!(count, 0);
    }
}
