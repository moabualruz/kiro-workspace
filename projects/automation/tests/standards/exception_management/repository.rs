#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::exception_management::{ExceptionDuration, ExceptionScope};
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
    fn test_store_and_retrieve_request() {
        let repo = InMemoryExceptionRequestRepository::new();
        let request = create_test_request("req-1", "dev-1", "ws-1");

        assert!(repo.store(&request).is_ok());

        let retrieved = repo.get_by_id("req-1").unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, "req-1");
    }

    #[test]
    fn test_store_duplicate_request() {
        let repo = InMemoryExceptionRequestRepository::new();
        let request = create_test_request("req-1", "dev-1", "ws-1");

        assert!(repo.store(&request).is_ok());
        assert!(repo.store(&request).is_err());
    }

    #[test]
    fn test_get_nonexistent_request() {
        let repo = InMemoryExceptionRequestRepository::new();
        let retrieved = repo.get_by_id("nonexistent").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_get_by_developer() {
        let repo = InMemoryExceptionRequestRepository::new();
        let req1 = create_test_request("req-1", "dev-1", "ws-1");
        let req2 = create_test_request("req-2", "dev-1", "ws-1");
        let req3 = create_test_request("req-3", "dev-2", "ws-1");

        assert!(repo.store(&req1).is_ok());
        assert!(repo.store(&req2).is_ok());
        assert!(repo.store(&req3).is_ok());

        let dev1_requests = repo.get_by_developer("dev-1").unwrap();
        assert_eq!(dev1_requests.len(), 2);

        let dev2_requests = repo.get_by_developer("dev-2").unwrap();
        assert_eq!(dev2_requests.len(), 1);
    }

    #[test]
    fn test_get_by_workspace() {
        let repo = InMemoryExceptionRequestRepository::new();
        let req1 = create_test_request("req-1", "dev-1", "ws-1");
        let req2 = create_test_request("req-2", "dev-1", "ws-2");
        let req3 = create_test_request("req-3", "dev-2", "ws-1");

        assert!(repo.store(&req1).is_ok());
        assert!(repo.store(&req2).is_ok());
        assert!(repo.store(&req3).is_ok());

        let ws1_requests = repo.get_by_workspace("ws-1").unwrap();
        assert_eq!(ws1_requests.len(), 2);

        let ws2_requests = repo.get_by_workspace("ws-2").unwrap();
        assert_eq!(ws2_requests.len(), 1);
    }

    #[test]
    fn test_get_pending_by_workspace() {
        let repo = InMemoryExceptionRequestRepository::new();
        let mut req1 = create_test_request("req-1", "dev-1", "ws-1");
        let req2 = create_test_request("req-2", "dev-1", "ws-1");

        // Mark req1 as approved
        req1.status = crate::standards::exception_management::RequestStatus::Approved;

        assert!(repo.store(&req1).is_ok());
        assert!(repo.store(&req2).is_ok());

        let pending = repo.get_pending_by_workspace("ws-1").unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, "req-2");
    }

    #[test]
    fn test_update_request() {
        let repo = InMemoryExceptionRequestRepository::new();
        let mut request = create_test_request("req-1", "dev-1", "ws-1");

        assert!(repo.store(&request).is_ok());

        request.status = crate::standards::exception_management::RequestStatus::Approved;
        assert!(repo.update(&request).is_ok());

        let retrieved = repo.get_by_id("req-1").unwrap().unwrap();
        assert_eq!(retrieved.status, crate::standards::exception_management::RequestStatus::Approved);
    }

    #[test]
    fn test_update_nonexistent_request() {
        let repo = InMemoryExceptionRequestRepository::new();
        let request = create_test_request("req-1", "dev-1", "ws-1");

        let result = repo.update(&request);
        assert!(result.is_err());
    }

    #[test]
    fn test_delete_request() {
        let repo = InMemoryExceptionRequestRepository::new();
        let request = create_test_request("req-1", "dev-1", "ws-1");

        assert!(repo.store(&request).is_ok());
        assert!(repo.delete("req-1").is_ok());

        let retrieved = repo.get_by_id("req-1").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_delete_nonexistent_request() {
        let repo = InMemoryExceptionRequestRepository::new();
        let result = repo.delete("nonexistent");
        assert!(result.is_err());
    }
}

