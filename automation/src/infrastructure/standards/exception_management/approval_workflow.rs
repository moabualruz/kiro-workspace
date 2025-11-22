use crate::infrastructure::standards::exception_management::{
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
    fn get_pending_requests(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>>;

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
    request_repository: std::sync::Arc<
        dyn crate::infrastructure::standards::exception_management::ExceptionRequestRepository,
    >,
    notification_service: std::sync::Arc<dyn NotificationService>,
}

impl DefaultExceptionApprovalWorkflow {
    /// Create a new approval workflow
    pub fn new(
        request_repository: std::sync::Arc<
            dyn crate::infrastructure::standards::exception_management::ExceptionRequestRepository,
        >,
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
            return Err(ExceptionManagementError::InvalidStatusTransition(format!(
                "Cannot route request with status: {}",
                request.status
            )));
        }

        // In a real implementation, this would send the request to an admin queue or notification system
        // For now, we just validate that the request is valid
        request
            .validate()
            .map_err(|e| ExceptionManagementError::ValidationError(e))?;

        Ok(())
    }

    fn get_pending_requests(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>> {
        self.request_repository
            .get_pending_by_workspace(workspace_id)
    }

    fn approve_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        notes: Option<String>,
    ) -> ExceptionManagementResult<ApprovedExceptionRecord> {
        // Retrieve the request
        let mut request = self
            .request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| {
                ExceptionManagementError::NotFound(format!(
                    "Exception request with ID {} not found",
                    request_id
                ))
            })?;

        // Validate that the request is in pending status
        if !matches!(request.status, RequestStatus::Pending) {
            return Err(ExceptionManagementError::InvalidStatusTransition(format!(
                "Cannot approve request with status: {}",
                request.status
            )));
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
        let mut request = self
            .request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| {
                ExceptionManagementError::NotFound(format!(
                    "Exception request with ID {} not found",
                    request_id
                ))
            })?;

        // Validate that the request is in pending status
        if !matches!(request.status, RequestStatus::Pending) {
            return Err(ExceptionManagementError::InvalidStatusTransition(format!(
                "Cannot reject request with status: {}",
                request.status
            )));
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
        let mut request = self
            .request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| {
                ExceptionManagementError::NotFound(format!(
                    "Exception request with ID {} not found",
                    request_id
                ))
            })?;

        // Validate that the request is in pending status
        if !matches!(request.status, RequestStatus::Pending) {
            return Err(ExceptionManagementError::InvalidStatusTransition(format!(
                "Cannot request modifications for request with status: {}",
                request.status
            )));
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
        let request = self
            .request_repository
            .get_by_id(request_id)?
            .ok_or_else(|| {
                ExceptionManagementError::NotFound(format!(
                    "Exception request with ID {} not found",
                    request_id
                ))
            })?;

        // Send notification to developer
        self.notification_service
            .notify_developer(&request.developer_id, request_id, decision)?;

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
