#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::exception_management::{
        ExceptionDuration, ExceptionScope, InMemoryExceptionRequestRepository,
        ExceptionRequestRepository,
    };
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_request(id: &str, developer_id: &str, workspace_id: &str) -> ExceptionRequest {
        ExceptionRequest::new(
            id.to_string(),
            developer_id.to_string(),
            workspace_id.to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        )
    }

    #[test]
    fn test_route_to_admin_valid_request() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

        let request = create_test_request("req-1", "dev-1", "ws-1");
        let result = workflow.route_to_admin(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_route_to_admin_invalid_status() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

        let mut request = create_test_request("req-1", "dev-1", "ws-1");
        request.status = RequestStatus::Approved;

        let result = workflow.route_to_admin(&request);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_pending_requests() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let req1 = create_test_request("req-1", "dev-1", "ws-1");
        let mut req2 = create_test_request("req-2", "dev-1", "ws-1");
        req2.status = RequestStatus::Approved;

        repo.store(&req1).unwrap();
        repo.store(&req2).unwrap();

        let pending = workflow.get_pending_requests("ws-1").unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, "req-1");
    }

    #[test]
    fn test_approve_exception() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let request = create_test_request("req-1", "dev-1", "ws-1");
        repo.store(&request).unwrap();

        let result = workflow.approve_exception("req-1", "admin-1", None);
        assert!(result.is_ok());

        let approved = result.unwrap();
        assert_eq!(approved.request_id, "req-1");
        assert_eq!(approved.approver_id, "admin-1");
        assert_eq!(approved.developer_id, "dev-1");
    }

    #[test]
    fn test_approve_exception_not_found() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

        let result = workflow.approve_exception("nonexistent", "admin-1", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_approve_exception_invalid_status() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let mut request = create_test_request("req-1", "dev-1", "ws-1");
        request.status = RequestStatus::Approved;
        repo.store(&request).unwrap();

        let result = workflow.approve_exception("req-1", "admin-1", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_reject_exception() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let request = create_test_request("req-1", "dev-1", "ws-1");
        repo.store(&request).unwrap();

        let result = workflow.reject_exception("req-1", "admin-1", "Not justified".to_string());
        assert!(result.is_ok());

        let updated = repo.get_by_id("req-1").unwrap().unwrap();
        assert!(matches!(updated.status, RequestStatus::Rejected(_)));
    }

    #[test]
    fn test_reject_exception_empty_reason() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let request = create_test_request("req-1", "dev-1", "ws-1");
        repo.store(&request).unwrap();

        let result = workflow.reject_exception("req-1", "admin-1", String::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_request_modifications() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let request = create_test_request("req-1", "dev-1", "ws-1");
        repo.store(&request).unwrap();

        let result = workflow.request_modifications("req-1", "admin-1", "Please provide more details".to_string());
        assert!(result.is_ok());

        let updated = repo.get_by_id("req-1").unwrap().unwrap();
        assert!(matches!(updated.status, RequestStatus::ModificationRequested(_)));
    }

    #[test]
    fn test_request_modifications_empty_feedback() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let request = create_test_request("req-1", "dev-1", "ws-1");
        repo.store(&request).unwrap();

        let result = workflow.request_modifications("req-1", "admin-1", String::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_notify_developer() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

        let request = create_test_request("req-1", "dev-1", "ws-1");
        repo.store(&request).unwrap();

        let result = workflow.notify_developer("req-1", ApprovalDecision::Approved);
        assert!(result.is_ok());
    }

    #[test]
    fn test_notify_developer_not_found() {
        let repo = std::sync::Arc::new(InMemoryExceptionRequestRepository::new());
        let notification = std::sync::Arc::new(DefaultNotificationService);
        let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

        let result = workflow.notify_developer("nonexistent", ApprovalDecision::Approved);
        assert!(result.is_err());
    }
}

