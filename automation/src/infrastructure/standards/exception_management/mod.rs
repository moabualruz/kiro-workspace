pub mod admin_api;
pub mod api;
pub mod approval_workflow;
pub mod auditor;
pub mod dashboard;
pub mod errors;
pub mod matcher;
pub mod models;
pub mod registry;
pub mod reporter;
pub mod reporting_api;
pub mod repository;
pub mod request_handler;

pub use approval_workflow::{
    ApprovalDecision, DefaultExceptionApprovalWorkflow, DefaultNotificationService,
    ExceptionApprovalWorkflow, NotificationService,
};
pub use auditor::{
    AuditLogEntry, AuditLogQuery, ExceptionAuditEventType, ExceptionAuditor,
    InMemoryExceptionAuditor,
};
pub use dashboard::{
    DashboardQuery, DefaultExceptionDashboard, ExceptionDashboard, PendingRequestDashboardItem,
};
pub use errors::{ExceptionManagementError, ExceptionManagementResult};
pub use matcher::{DefaultExceptionMatcher, ExceptionMatcher};
pub use models::{
    ApprovedExceptionRecord, ExceptionDuration, ExceptionRequest, ExceptionScope, ExceptionStatus,
    RequestStatus,
};
pub use registry::{DateRange, ExceptionQuery, ExceptionRegistry, InMemoryExceptionRegistry};
pub use reporter::{
    ApprovalMetrics, DefaultExceptionReporter, DeveloperExceptionStats, ExceptionReporter,
    ExceptionUsageReport, ProjectExceptionStats, ReportQuery, StandardExceptionStats,
};
pub use repository::{ExceptionRequestRepository, InMemoryExceptionRequestRepository};
pub use request_handler::{
    CreateExceptionRequest, DefaultExceptionRequestHandler, ExceptionRequestHandler,
};
