pub mod errors;
pub mod models;
pub mod request_handler;
pub mod repository;
pub mod approval_workflow;
pub mod dashboard;
pub mod registry;
pub mod matcher;
pub mod auditor;
pub mod reporter;
pub mod api;
pub mod admin_api;
pub mod reporting_api;

pub use errors::{ExceptionManagementError, ExceptionManagementResult};
pub use models::{
    ApprovedExceptionRecord, ExceptionDuration, ExceptionRequest, ExceptionScope,
    ExceptionStatus, RequestStatus,
};
pub use request_handler::{
    CreateExceptionRequest, DefaultExceptionRequestHandler, ExceptionRequestHandler,
};
pub use repository::{
    ExceptionRequestRepository, InMemoryExceptionRequestRepository,
};
pub use approval_workflow::{
    ApprovalDecision, DefaultExceptionApprovalWorkflow, DefaultNotificationService,
    ExceptionApprovalWorkflow, NotificationService,
};
pub use dashboard::{
    DashboardQuery, DefaultExceptionDashboard, ExceptionDashboard, PendingRequestDashboardItem,
};
pub use registry::{
    DateRange, ExceptionQuery, ExceptionRegistry, InMemoryExceptionRegistry,
};
pub use matcher::{
    DefaultExceptionMatcher, ExceptionMatcher,
};
pub use auditor::{
    AuditLogEntry, AuditLogQuery, ExceptionAuditEventType, ExceptionAuditor,
    InMemoryExceptionAuditor,
};
pub use reporter::{
    ApprovalMetrics, DefaultExceptionReporter, DeveloperExceptionStats, ExceptionReporter,
    ExceptionUsageReport, ProjectExceptionStats, ReportQuery, StandardExceptionStats,
};
