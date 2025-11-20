use crate::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionManagementError, ExceptionManagementResult, ExceptionRequest,
    RequestStatus,
};
use chrono::Utc;
use uuid::Uuid;

/// Approval decision for an exception request
#[derive(Debug, Clone)]
pub enum ApprovalDecision {
    /// Exception was approved
    Approved,
    /// Exception was rejected with a reason
    Rejected(String),
    /// Exception requires modifications with feedback
    ModificationRequested(String),
}

/// Trait for managing exception approval workflow
pub trait ExceptionApprovalWorkflow: Send + Sync {
    /// Route an exception request to the workspace administrator
    fn route_to_admin(&self, request: &ExceptionRequest) -> ExceptionManagementResult<()>;

    /// Get all pending exception requests for an administrator
    fn get_pending_requests(&self, workspace_id: &str) -> ExceptionManagementResult<Vec<ExceptionRequest>>;

    /// Approve an exception request
    fn approve_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        notes: Option<String>,
    ) -> ExceptionManagementResult<ApprovedExceptionRecord>;

    /// Reject an exception request
    fn reject_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        reason: String,
    ) -> ExceptionManagementResult<()>;

    /// Request modifications to an exception request
    fn request_modifications(
        &self,
        request_id: &str,
        approver_id: &str,
        feedback: String,
    ) -> ExceptionManagementResult<()>;

    /// Notify a developer of an approval decision
    fn notify_developer(
        &self,
        request_id: &str,
        decision: ApprovalDecision,
    ) -> ExceptionManagementResult<()>;
}

/// Default implementation of ExceptionApprovalWorkflow
pub struct DefaultExceptionApprovalWorkflow {
    request_repository: std::sync::Arc<dyn crate::standards::exception_management::ExceptionRequestRepository>,
    notification_service: std::sync::Arc<dyn NotificationService>,
}

impl DefaultExceptionApprovalWorkflow {
    /// Create a new approval workflow
    pub fn new(
        request_repository: std::sync::Arc<dyn crate::standards::exception_management::ExceptionRequestRepository>,
        notification_service: std::sync::Arc<dyn NotificationService>,
    ) -> Self {
        Self {
            request_repository,
            notification_service,
        }
    }
}

impl ExceptionApprovalWorkflow for DefaultExceptionApprovalWorkflow {
    fn route_to_admin(&self, request: &ExceptionRequest) -> ExceptionManagementResult<()> {
        // Validate that the request is in pending status
        if !matches!(request.status, RequestStatus::Pending) {
            return Err(ExceptionManagementError::InvalidStatusTransition(
                format!("Cannot route request with status: {}", request.status),
            ));
        }

        // In a real implementation, this would send the request to an admin queue or notification system
        // For now, we just validate that the request is valid
        request.validate()
            .map_err(|e| ExceptionManagementError::ValidationError(e))?;

        Ok(())
    }

    fn get_pending_requests(&self, workspace_id: &str) -> ExceptionManagementResult<Vec<ExceptionRequest>> {
        self.request_repository.get_pending_by_workspace(workspace_id)
    }

    fn approve_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        notes: Option<String>,
    ) -> ExceptionManagementResult<ApprovedExceptionRecord> {
        // Retrieve the request
        let mut request = self.request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| ExceptionManagementError::NotFound(
                format!("Exception request with ID {} not found", request_id)
            ))?;

        // Validate that the request is in pending status
        if !matches!(request.status, RequestStatus::Pending) {
            return Err(ExceptionManagementError::InvalidStatusTransition(
                format!("Cannot approve request with status: {}", request.status),
            ));
        }

        // Validate approver ID
        if approver_id.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Approver ID cannot be empty".to_string(),
            ));
        }

        // Create the approved exception record
        let exception_id = Uuid::new_v4().to_string();
        let approved_record = ApprovedExceptionRecord::new(
            exception_id,
            request_id.to_string(),
            request.developer_id.clone(),
            request.workspace_id.clone(),
            request.standard_id.clone(),
            request.standard_name.clone(),
            request.violation_location.clone(),
            request.rationale.clone(),
            request.scope.clone(),
            request.duration.clone(),
            approver_id.to_string(),
            notes,
        );

        // Update the request status to approved
        request.status = RequestStatus::Approved;
        request.updated_at = Utc::now();
        self.request_repository.update(&request)?;

        Ok(approved_record)
    }

    fn reject_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        reason: String,
    ) -> ExceptionManagementResult<()> {
        // Retrieve the request
        let mut request = self.request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| ExceptionManagementError::NotFound(
                format!("Exception request with ID {} not found", request_id)
            ))?;

        // Validate that the request is in pending status
        if !matches!(request.status, RequestStatus::Pending) {
            return Err(ExceptionManagementError::InvalidStatusTransition(
                format!("Cannot reject request with status: {}", request.status),
            ));
        }

        // Validate approver ID
        if approver_id.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Approver ID cannot be empty".to_string(),
            ));
        }

        // Validate reason
        if reason.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Rejection reason cannot be empty".to_string(),
            ));
        }

        // Update the request status to rejected
        request.status = RequestStatus::Rejected(reason);
        request.updated_at = Utc::now();
        self.request_repository.update(&request)?;

        Ok(())
    }

    fn request_modifications(
        &self,
        request_id: &str,
        approver_id: &str,
        feedback: String,
    ) -> ExceptionManagementResult<()> {
        // Retrieve the request
        let mut request = self.request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| ExceptionManagementError::NotFound(
                format!("Exception request with ID {} not found", request_id)
            ))?;

        // Validate that the request is in pending status
        if !matches!(request.status, RequestStatus::Pending) {
            return Err(ExceptionManagementError::InvalidStatusTransition(
                format!("Cannot request modifications for request with status: {}", request.status),
            ));
        }

        // Validate approver ID
        if approver_id.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Approver ID cannot be empty".to_string(),
            ));
        }

        // Validate feedback
        if feedback.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Feedback cannot be empty".to_string(),
            ));
        }

        // Update the request status to modification requested
        request.status = RequestStatus::ModificationRequested(feedback);
        request.updated_at = Utc::now();
        self.request_repository.update(&request)?;

        Ok(())
    }

    fn notify_developer(
        &self,
        request_id: &str,
        decision: ApprovalDecision,
    ) -> ExceptionManagementResult<()> {
        // Retrieve the request to get developer information
        let request = self.request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| ExceptionManagementError::NotFound(
                format!("Exception request with ID {} not found", request_id)
            ))?;

        // Send notification to developer
        self.notification_service.notify_developer(
            &request.developer_id,
            request_id,
            decision,
        )?;

        Ok(())
    }
}

/// Trait for sending notifications to developers
pub trait NotificationService: Send + Sync {
    /// Notify a developer of an approval decision
    fn notify_developer(
        &self,
        developer_id: &str,
        request_id: &str,
        decision: ApprovalDecision,
    ) -> ExceptionManagementResult<()>;
}

/// Default implementation of NotificationService (no-op)
pub struct DefaultNotificationService;

impl NotificationService for DefaultNotificationService {
    fn notify_developer(
        &self,
        _developer_id: &str,
        _request_id: &str,
        _decision: ApprovalDecision,
    ) -> ExceptionManagementResult<()> {
        // In a real implementation, this would send an email or other notification
        // For now, we just return success
        Ok(())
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
