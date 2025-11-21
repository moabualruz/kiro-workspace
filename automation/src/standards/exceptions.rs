use crate::standards::exception_management::{
    ApprovedExceptionRecord, CreateExceptionRequest, DefaultExceptionApprovalWorkflow,
    DefaultExceptionMatcher, DefaultExceptionReporter, DefaultExceptionRequestHandler,
    ExceptionApprovalWorkflow, ExceptionAuditor, ExceptionMatcher,
    ExceptionManagementResult, ExceptionQuery, ExceptionRegistry,
    ExceptionReporter, ExceptionRequest, ExceptionRequestHandler, ExceptionRequestRepository,
    InMemoryExceptionAuditor, InMemoryExceptionRegistry,
    InMemoryExceptionRequestRepository,
};
use crate::standards::enforcement_types::StandardViolation;
use std::sync::Arc;

/// Exception Manager trait for managing standards exceptions
pub trait ExceptionManager: Send + Sync {
    /// Request an exception for a standards violation
    fn request_exception(&self, request: CreateExceptionRequest) -> ExceptionManagementResult<ExceptionRequest>;

    /// List pending exception requests for a workspace
    fn list_pending_exceptions(&self, workspace_id: &str) -> ExceptionManagementResult<Vec<ExceptionRequest>>;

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

    /// Check if an exception applies to a violation
    fn check_exception(
        &self,
        violation: &StandardViolation,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>>;

    /// List active exceptions for a workspace
    fn list_active_exceptions(&self, workspace_id: &str) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;

    /// Generate exception usage report
    fn report_exception_usage(
        &self,
        workspace_id: &str,
        filters: Option<ExceptionQuery>,
    ) -> ExceptionManagementResult<String>;

    /// Revoke an active exception
    fn revoke_exception(
        &self,
        exception_id: &str,
        reason: String,
    ) -> ExceptionManagementResult<()>;

    /// Get exception by ID
    fn get_exception(&self, exception_id: &str) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>>;

    /// Get exception request by ID
    fn get_request(&self, request_id: &str) -> ExceptionManagementResult<Option<ExceptionRequest>>;
}

/// Default implementation of ExceptionManager
pub struct DefaultExceptionManager {
    request_handler: Arc<dyn ExceptionRequestHandler>,
    approval_workflow: Arc<dyn ExceptionApprovalWorkflow>,
    exception_matcher: Arc<dyn ExceptionMatcher>,
    exception_registry: Arc<dyn ExceptionRegistry>,
    request_repository: Arc<dyn ExceptionRequestRepository>,
    exception_reporter: Arc<dyn ExceptionReporter>,
    auditor: Arc<dyn ExceptionAuditor>,
}

impl DefaultExceptionManager {
    /// Create a new exception manager with default implementations
    pub fn new() -> Self {
        let request_repository = Arc::new(InMemoryExceptionRequestRepository::new());
        let exception_registry = Arc::new(InMemoryExceptionRegistry::new());
        let auditor = Arc::new(InMemoryExceptionAuditor::new());
        let notification_service = Arc::new(crate::standards::exception_management::DefaultNotificationService);

        let request_handler = Arc::new(DefaultExceptionRequestHandler);
        let approval_workflow = Arc::new(DefaultExceptionApprovalWorkflow::new(
            request_repository.clone(),
            notification_service,
        ));
        let exception_matcher = Arc::new(DefaultExceptionMatcher::new(exception_registry.clone()));
        let exception_reporter = Arc::new(DefaultExceptionReporter::new(exception_registry.clone()));

        Self {
            request_handler,
            approval_workflow,
            exception_matcher,
            exception_registry,
            request_repository,
            exception_reporter,
            auditor,
        }
    }

    /// Create a new exception manager with custom implementations
    pub fn with_components(
        request_handler: Arc<dyn ExceptionRequestHandler>,
        approval_workflow: Arc<dyn ExceptionApprovalWorkflow>,
        exception_matcher: Arc<dyn ExceptionMatcher>,
        exception_registry: Arc<dyn ExceptionRegistry>,
        request_repository: Arc<dyn ExceptionRequestRepository>,
        exception_reporter: Arc<dyn ExceptionReporter>,
        auditor: Arc<dyn ExceptionAuditor>,
    ) -> Self {
        Self {
            request_handler,
            approval_workflow,
            exception_matcher,
            exception_registry,
            request_repository,
            exception_reporter,
            auditor,
        }
    }
}

impl Default for DefaultExceptionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ExceptionManager for DefaultExceptionManager {
    fn request_exception(&self, request: CreateExceptionRequest) -> ExceptionManagementResult<ExceptionRequest> {
        // Create the exception request
        let exception_request = self.request_handler.create_request(request)?;

        // Store the request
        self.request_repository.store(&exception_request)?;

        // Route to admin
        self.approval_workflow.route_to_admin(&exception_request)?;

        Ok(exception_request)
    }

    fn list_pending_exceptions(&self, workspace_id: &str) -> ExceptionManagementResult<Vec<ExceptionRequest>> {
        self.approval_workflow.get_pending_requests(workspace_id)
    }

    fn approve_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        notes: Option<String>,
    ) -> ExceptionManagementResult<ApprovedExceptionRecord> {
        // Approve the exception
        let approved_record = self.approval_workflow.approve_exception(request_id, approver_id, notes)?;

        // Register the exception
        self.exception_registry.register_exception(&approved_record)?;

        // Notify the developer
        self.approval_workflow.notify_developer(
            request_id,
            crate::standards::exception_management::ApprovalDecision::Approved,
        )?;

        Ok(approved_record)
    }

    fn reject_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        reason: String,
    ) -> ExceptionManagementResult<()> {
        // Reject the exception
        self.approval_workflow.reject_exception(request_id, approver_id, reason.clone())?;

        // Notify the developer
        self.approval_workflow.notify_developer(
            request_id,
            crate::standards::exception_management::ApprovalDecision::Rejected(reason),
        )?;

        Ok(())
    }

    fn request_modifications(
        &self,
        request_id: &str,
        approver_id: &str,
        feedback: String,
    ) -> ExceptionManagementResult<()> {
        // Request modifications
        self.approval_workflow.request_modifications(request_id, approver_id, feedback.clone())?;

        // Notify the developer
        self.approval_workflow.notify_developer(
            request_id,
            crate::standards::exception_management::ApprovalDecision::ModificationRequested(feedback),
        )?;

        Ok(())
    }

    fn check_exception(
        &self,
        violation: &StandardViolation,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>> {
        // Find matching exception
        self.exception_matcher.find_exception_for_violation(violation, workspace_id)
    }

    fn list_active_exceptions(&self, workspace_id: &str) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        self.exception_registry.get_active_exceptions(workspace_id)
    }

    fn report_exception_usage(
        &self,
        workspace_id: &str,
        _filters: Option<ExceptionQuery>,
    ) -> ExceptionManagementResult<String> {
        // Get all active exceptions for the workspace
        let exceptions = self.exception_registry.get_active_exceptions(workspace_id)?;
        
        // Generate a simple report
        let mut report = format!(
            "Exception Usage Report for workspace: {}\nTotal active exceptions: {}\n\n",
            workspace_id,
            exceptions.len()
        );
        
        // Group by standard
        let mut by_standard: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for exc in &exceptions {
            *by_standard.entry(exc.standard_id.clone()).or_insert(0) += 1;
        }
        
        report.push_str("Exceptions by Standard:\n");
        for (standard_id, count) in by_standard {
            report.push_str(&format!("  {}: {}\n", standard_id, count));
        }
        
        Ok(report)
    }

    fn revoke_exception(
        &self,
        exception_id: &str,
        reason: String,
    ) -> ExceptionManagementResult<()> {
        // Revoke the exception
        self.exception_registry.revoke_exception(exception_id, reason)?;

        Ok(())
    }

    fn get_exception(&self, exception_id: &str) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>> {
        self.exception_registry.get_by_id(exception_id)
    }

    fn get_request(&self, request_id: &str) -> ExceptionManagementResult<Option<ExceptionRequest>> {
        self.request_repository.get_by_id(request_id)
    }
}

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
