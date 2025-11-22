#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::{ViolationSeverity, CodeLocation};
    use crate::standards::exception_management::models::{ExceptionScope, ExceptionDuration, RequestStatus};

    fn create_test_request() -> CreateExceptionRequest {
        CreateExceptionRequest {
            developer_id: "dev-1".to_string(),
            workspace_id: "ws-1".to_string(),
            standard_id: "std-1".to_string(),
            standard_name: "Standard 1".to_string(),
            violation_location: CodeLocation::new(
                "src/main.rs".to_string(),
                10,
                5,
                "context".to_string(),
            ),
            rationale: "This is a valid rationale for the exception".to_string(),
            scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
            duration: ExceptionDuration::Permanent,
        }
    }

    fn create_test_violation() -> StandardViolation {
        StandardViolation::new(
            "std-1".to_string(),
            "Standard 1".to_string(),
            "rule-1".to_string(),
            ViolationSeverity::Error,
            CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
            "Test violation".to_string(),
            "code snippet".to_string(),
        )
    }

    #[test]
    fn test_request_exception() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let result = manager.request_exception(request);
        assert!(result.is_ok());

        let exception_request = result.unwrap();
        assert_eq!(exception_request.developer_id, "dev-1");
        assert_eq!(exception_request.status, RequestStatus::Pending);
    }

    #[test]
    fn test_list_pending_exceptions() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        manager.request_exception(request).unwrap();

        let pending = manager.list_pending_exceptions("ws-1").unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].developer_id, "dev-1");
    }

    #[test]
    fn test_approve_exception() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();

        let result = manager.approve_exception(&exception_request.id, "admin-1", None);
        assert!(result.is_ok());

        let approved = result.unwrap();
        assert_eq!(approved.approver_id, "admin-1");
        assert_eq!(approved.developer_id, "dev-1");
    }

    #[test]
    fn test_reject_exception() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();

        let result = manager.reject_exception(&exception_request.id, "admin-1", "Not justified".to_string());
        assert!(result.is_ok());

        let updated = manager.get_request(&exception_request.id).unwrap().unwrap();
        assert!(matches!(updated.status, RequestStatus::Rejected(_)));
    }

    #[test]
    fn test_request_modifications() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();

        let result = manager.request_modifications(
            &exception_request.id,
            "admin-1",
            "Please provide more details".to_string(),
        );
        assert!(result.is_ok());

        let updated = manager.get_request(&exception_request.id).unwrap().unwrap();
        assert!(matches!(updated.status, RequestStatus::ModificationRequested(_)));
    }

    #[test]
    fn test_check_exception_with_matching_exception() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();
        manager.approve_exception(&exception_request.id, "admin-1", None).unwrap();

        let violation = create_test_violation();
        let result = manager.check_exception(&violation, "ws-1").unwrap();

        assert!(result.is_some());
    }

    #[test]
    fn test_check_exception_no_matching_exception() {
        let manager = DefaultExceptionManager::new();

        let violation = create_test_violation();
        let result = manager.check_exception(&violation, "ws-1").unwrap();

        assert!(result.is_none());
    }

    #[test]
    fn test_list_active_exceptions() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();
        manager.approve_exception(&exception_request.id, "admin-1", None).unwrap();

        let active = manager.list_active_exceptions("ws-1").unwrap();
        assert_eq!(active.len(), 1);
    }

    #[test]
    fn test_revoke_exception() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();
        let approved = manager.approve_exception(&exception_request.id, "admin-1", None).unwrap();

        let result = manager.revoke_exception(&approved.id, "No longer needed".to_string());
        assert!(result.is_ok());

        let revoked = manager.get_exception(&approved.id).unwrap().unwrap();
        assert!(matches!(revoked.status, crate::standards::exception_management::ExceptionStatus::Revoked(_)));
    }

    #[test]
    fn test_get_exception() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();
        let approved = manager.approve_exception(&exception_request.id, "admin-1", None).unwrap();

        let result = manager.get_exception(&approved.id).unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap().id, approved.id);
    }

    #[test]
    fn test_get_request() {
        let manager = DefaultExceptionManager::new();
        let request = create_test_request();

        let exception_request = manager.request_exception(request).unwrap();

        let result = manager.get_request(&exception_request.id).unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap().id, exception_request.id);
    }
}

