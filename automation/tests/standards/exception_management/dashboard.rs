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

