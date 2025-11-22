use crate::infrastructure::standards::enforcement_types::StandardViolation;
use crate::infrastructure::standards::exception_management::{
    ApprovedExceptionRecord, CreateExceptionRequest, DefaultExceptionApprovalWorkflow,
    DefaultExceptionMatcher, DefaultExceptionReporter, DefaultExceptionRequestHandler,
    ExceptionApprovalWorkflow, ExceptionAuditor, ExceptionManagementResult, ExceptionMatcher,
    ExceptionQuery, ExceptionRegistry, ExceptionReporter, ExceptionRequest,
    ExceptionRequestHandler, ExceptionRequestRepository, InMemoryExceptionAuditor,
    InMemoryExceptionRegistry, InMemoryExceptionRequestRepository,
};
use std::sync::Arc;

/// Exception Manager trait for managing standards exceptions
pub trait ExceptionManager: Send + Sync {
    /// Request an exception for a standards violation
    fn request_exception(
        &self,
        request: CreateExceptionRequest,
    ) -> ExceptionManagementResult<ExceptionRequest>;

    /// List pending exception requests for a workspace
    fn list_pending_exceptions(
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

    /// Check if an exception applies to a violation
    fn check_exception(
        &self,
        violation: &StandardViolation,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>>;

    /// List active exceptions for a workspace
    fn list_active_exceptions(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>>;

    /// Generate exception usage report
    fn report_exception_usage(
        &self,
        workspace_id: &str,
        filters: Option<ExceptionQuery>,
    ) -> ExceptionManagementResult<String>;

    /// Revoke an active exception
    fn revoke_exception(&self, exception_id: &str, reason: String)
        -> ExceptionManagementResult<()>;

    /// Get exception by ID
    fn get_exception(
        &self,
        exception_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>>;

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
        let notification_service = Arc::new(
            crate::infrastructure::standards::exception_management::DefaultNotificationService,
        );

        let request_handler = Arc::new(DefaultExceptionRequestHandler);
        let approval_workflow = Arc::new(DefaultExceptionApprovalWorkflow::new(
            request_repository.clone(),
            notification_service,
        ));
        let exception_matcher = Arc::new(DefaultExceptionMatcher::new(exception_registry.clone()));
        let exception_reporter =
            Arc::new(DefaultExceptionReporter::new(exception_registry.clone()));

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
    fn request_exception(
        &self,
        request: CreateExceptionRequest,
    ) -> ExceptionManagementResult<ExceptionRequest> {
        // Create the exception request
        let exception_request = self.request_handler.create_request(request)?;

        // Store the request
        self.request_repository.store(&exception_request)?;

        // Route to admin
        self.approval_workflow.route_to_admin(&exception_request)?;

        Ok(exception_request)
    }

    fn list_pending_exceptions(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ExceptionRequest>> {
        self.approval_workflow.get_pending_requests(workspace_id)
    }

    fn approve_exception(
        &self,
        request_id: &str,
        approver_id: &str,
        notes: Option<String>,
    ) -> ExceptionManagementResult<ApprovedExceptionRecord> {
        // Approve the exception
        let approved_record =
            self.approval_workflow
                .approve_exception(request_id, approver_id, notes)?;

        // Register the exception
        self.exception_registry
            .register_exception(&approved_record)?;

        // Notify the developer
        self.approval_workflow.notify_developer(
            request_id,
            crate::infrastructure::standards::exception_management::ApprovalDecision::Approved,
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
        self.approval_workflow
            .reject_exception(request_id, approver_id, reason.clone())?;

        // Notify the developer
        self.approval_workflow.notify_developer(
            request_id,
            crate::infrastructure::standards::exception_management::ApprovalDecision::Rejected(
                reason,
            ),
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
        self.approval_workflow
            .request_modifications(request_id, approver_id, feedback.clone())?;

        // Notify the developer
        self.approval_workflow.notify_developer(
            request_id,
            crate::infrastructure::standards::exception_management::ApprovalDecision::ModificationRequested(feedback),
        )?;

        Ok(())
    }

    fn check_exception(
        &self,
        violation: &StandardViolation,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>> {
        // Find matching exception
        self.exception_matcher
            .find_exception_for_violation(violation, workspace_id)
    }

    fn list_active_exceptions(
        &self,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<ApprovedExceptionRecord>> {
        self.exception_registry.get_active_exceptions(workspace_id)
    }

    fn report_exception_usage(
        &self,
        workspace_id: &str,
        _filters: Option<ExceptionQuery>,
    ) -> ExceptionManagementResult<String> {
        // Get all active exceptions for the workspace
        let exceptions = self
            .exception_registry
            .get_active_exceptions(workspace_id)?;

        // Generate a simple report
        let mut report = format!(
            "Exception Usage Report for workspace: {}\nTotal active exceptions: {}\n\n",
            workspace_id,
            exceptions.len()
        );

        // Group by standard
        let mut by_standard: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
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
        self.exception_registry
            .revoke_exception(exception_id, reason)?;

        Ok(())
    }

    fn get_exception(
        &self,
        exception_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>> {
        self.exception_registry.get_by_id(exception_id)
    }

    fn get_request(&self, request_id: &str) -> ExceptionManagementResult<Option<ExceptionRequest>> {
        self.request_repository.get_by_id(request_id)
    }
}
